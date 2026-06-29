# PuMClone — Improvement Plan v2

**Date:** June 29, 2026
**Scope:** Re-review after the "Implement IMPROVEMENTS.md P0–P2" changes.
**Reviewed:** the new `iupac` module, the reworked `restriction`/`enzymes`/`genbank`/`orf` code, the consolidated `project`/`history` state, the Tauri command layer, the CI workflow, and the frontend save/open wiring.

---

## 1. What got fixed since v1

Most of the v1 plan has landed, and the implementations are sound:

- **Version control + CI.** The repo is now under git with a clean baseline, and `.github/workflows/ci.yml` runs `fmt`, `clippy -D warnings`, `test`, and the frontend `tsc` build on every push.
- **Project persistence.** `SavedProject` (versioned), `to_saved`/`load_saved`, and `save_project`/`open_project` commands are wired to "Save Project" / "Open Project" buttons in the UI. Work survives a restart now.
- **Strand-aware restriction cuts.** `RestrictionEnzyme` gained `cut_index_forward` / `cut_index_reverse`, palindromes derive the reverse offset automatically, and the three Type IIS enzymes are modeled with asymmetric offsets.
- **IUPAC matching.** The new `iupac` module handles degenerate bases in both the recognition site and the sequence, with tests.
- **Overhang metadata.** `DigestFragment` now carries `overhang_5` / `overhang_length`.
- **History consolidated.** The dead `HistoryLog` undo/redo stacks are gone; it is now a clean append-only log, and a `record_change` helper means *every* mutating command logs an event. Snapshots are capped at 50.
- **`reverse_complement` deduplicated** (single copy in `pum-core`, reused everywhere).
- **GenBank robustness.** Qualifier continuation now tracks an explicit `open_qualifier_key` (the `HashMap`-ordering bug is fixed), single-base features parse, and `join`/`order` strings are preserved in a `_location_raw` qualifier.
- **ORF topology + panics.** `find_orfs_with_topology` handles circular wraparound and `detect_orfs` passes the sequence's topology; `load_sample_puc19` returns `Result` instead of panicking.
- **GC deduplicated.** The frontend reads `get_sequence_stats` instead of recomputing GC in JavaScript.

That clears essentially all of v1's P0, most of P1, and the bulk of P2. The remaining work is narrower and falls into three areas: a couple of correctness issues that the new code introduced or left open, a real testing gap, and the deferred UX features.

---

## 2. P1 — Correctness still open

### 2.1 Type IIS reverse-strand cut direction is still wrong
This is the most important remaining bug. `top_strand_cut(position, -1)` returns `position + cut_index_reverse`, and for the Type IIS enzymes `cut_index_reverse` is set to `1`. But when a Type IIS recognition site lands on the **bottom** strand (its reverse complement, e.g. `GAGACC` for BsaI, appears on the top strand at `position`), the actual top-strand cut is **upstream** of the motif — roughly `position − 5` — not `position + 1`, which lands inside the motif. So both the magnitude and the direction are wrong for reverse-strand Type IIS sites.

The existing test `bsai_forward_and_reverse_cuts_differ` only asserts `fwd != rev` and hard-codes `rev == 21`; it does not check biological correctness, so it passes despite the bug. This matters because Golden Gate (a roadmap feature) depends entirely on correct Type IIS cut placement. Fix: compute the reverse-strand cut as an upstream offset (with wrap-around for circular sequences) and add a test against a known construct where the BsaI overhang sequence is verified.

### 2.2 Overhang polarity (5′ vs 3′) is not represented
`annotate_overhang` always reads the bases immediately 3′ of the cut on the top strand and stores them as `overhang_5`, treating every enzyme as a 5′ overhang. But several enzymes in the table leave **3′ overhangs** (PstI, KpnI, SacI, ApaI) and several are blunt (SmaI, EcoRV, PvuII, DraI, ScaI). Right now a blunt cutter and a 3′-overhang cutter are indistinguishable in the output. Model the overhang as signed (positive = 5′, negative = 3′, zero = blunt) and compute the actual overhang bases accordingly. Like 2.1, this is a prerequisite for trustworthy cloning simulation.

### 2.3 Compound / origin-spanning GenBank features are still geometrically wrong
Preserving the raw location string in `_location_raw` is a good interim step, but the feature's actual `start`/`end` are still collapsed to `min..max` of all coordinates. For a feature that crosses the origin of a circular plasmid — `join(2600..2686,1..100)` — this yields `0..2686`, i.e. a feature spanning almost the entire plasmid, which renders incorrectly on the map. The real fix is to model a feature location as a list of segments (`Vec<(start, end)>`) so wrapped and multi-exon features draw correctly. If that is too large for now, at least special-case the origin-spanning `join` so the map is not misleading.

---

## 3. P2 — Robustness

### 3.1 `record_change` fires before the operation can fail
In commands like `update_sequence`, `add_feature`, and `delete_feature`, `record_change` (which takes a snapshot *and* pushes a history event) runs **before** `get_sequence_mut`, which can return "Sequence not found". On that path the app records a no-op snapshot and a misleading history entry for an action that never happened — and it consumes an undo slot. Validate that the target exists (or perform the mutation) first, and only record the change on success.

### 3.2 `Alphabet` is still modeled but unused
Carryover from v1: `SequenceDocument` carries DNA/RNA/Protein but all logic assumes DNA. Either validate it where DNA is required (reject protein input to restriction/ORF) or explicitly document the app as DNA-only for now.

### 3.3 `run()` still panics on startup
Minor and somewhat idiomatic for Tauri, but `.expect("error while running tauri application")` will hard-crash on a context/setup failure. Low priority; consider logging and a graceful message.

---

## 4. P3 — Testing (now the biggest gap)

Coverage improved (12 tests vs. 8), but it is unevenly distributed and the **newest, most complex code is the least tested**:

- **`orf.rs` has zero tests** despite gaining the circular-wraparound and multi-frame logic in this round. This is the highest-risk untested module. Add tests for: forward/reverse multi-frame detection, `min_length` filtering, an ORF that wraps the origin in a circular sequence, and the de-duplication in `find_wraparound_orfs`.
- **No restriction-digest correctness tests beyond EcoRI.** Add the Type IIS reverse-strand case from 2.1 and a 3′-overhang case from 2.2 once those are fixed.
- **No GenBank round-trip test.** Assert that `write_genbank` → `parse_genbank` preserves feature coordinates, labels, and topology. (Note the writer currently emits `_location_raw` as a literal `/qualifier`, which would not round-trip cleanly — worth a test to catch that.)
- **No persistence test.** Assert `to_saved` → serialize → deserialize → `load_saved` preserves project and history.
- **No frontend tests at all.** Add Vitest + React Testing Library and cover the store reducers (undo/redo flags, active-sequence selection) and the circular-map angle/coordinate math.
- **CI lint depth.** The frontend job runs `tsc` only; adding ESLint + Prettier (and `cargo fmt`/`clippy` are already there) would round out the gate.

A reasonable bar: no new feature work until `orf.rs` and the digest correctness paths have tests, since those are the modules most likely to produce silently-wrong science.

---

## 5. P4 — Features / UX (deferred from v1)

Still open and now unblocked by the persistence + correctness work:

1. **Manual feature create / edit UI.** The `add_feature` command exists but nothing in the UI calls it — users can delete annotations but not create or edit them. This is the highest-value UX gap.
2. **Keyboard shortcuts.** The product is positioned as "keyboard-first" in `PLAN.md`, but the only key/mouse handling is drag-to-rotate on the map. Add undo/redo, save/open, tab switching, and import/export shortcuts.
3. **Sticky-end-aware cloning** (restriction ligation, then Gibson/Golden Gate), building directly on the fixes in 2.1–2.2.

---

## 6. Suggested order for this round

1. Fix Type IIS reverse cut + overhang polarity (2.1, 2.2) **with** their regression tests — these are correctness bugs that also unblock cloning features.
2. Backfill `orf.rs` tests and a GenBank round-trip test (P3) — lock down the recently-changed code.
3. Move `record_change` to fire only on success (3.1).
4. Add the manual feature-editing UI and keyboard shortcuts (P4 #1, #2).
5. Tackle compound/origin-spanning feature geometry (2.3) when you next touch the map renderer.

Items 1–3 are small and high-leverage; 2.3 is the one larger piece and can wait until the segmented-location model is worth building.
