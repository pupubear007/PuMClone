# PuMClone — Improvement Plan

**Date:** June 29, 2026
**Scope:** v0.1 codebase review + recommendations
**Reviewed:** all Rust crates (`pum-core`, `pum-bio`, `pum-io`), the Tauri command layer, and the React frontend.

---

## 1. Where the project stands

PuMClone is a well-organized Tauri 2 + React workspace with a clean separation between a Rust core (document model, history), a bio layer (enzymes, ORFs, digests), an I/O layer (GenBank/FASTA), and a Zustand-driven UI. The data model is sensible, serialization is consistent across the Rust/TypeScript boundary, and the code is readable. For a v0.1 the foundation is solid.

The gaps fall into two buckets: **engineering hygiene that should exist before any new feature work**, and **correctness issues in the biology code that will produce wrong results for real plasmids**. The sections below are ordered by priority — P0 items are foundational and cheap; P1 are correctness bugs that undermine trust in results; P2–P3 are architecture and testing; P4 sketches the feature direction.

---

## 2. P0 — Foundations (do these first)

### 2.1 Put the project under version control
The repository is **not a git repo** (no `.git`, no commit history). This is the single highest-priority fix: there is currently no safety net, no way to review changes, and no basis for CI. Initialize git, commit the current state as a baseline, and adopt a simple branch-per-change workflow. The `.gitignore` is already correct (`target/`, `node_modules/`, `dist/`).

### 2.2 Add project persistence (save / open `.pum` project)
The entire `Project` lives in an in-memory `Mutex<AppState>` and is **lost when the app closes** — there is no command to save or reopen a project. This directly contradicts the "history is data" principle in `PLAN.md`. Add `save_project`/`open_project` Tauri commands that serialize `Project` (and ideally the history log) to a JSON file. This is small — the structs already derive `Serialize`/`Deserialize` — and it is the most visible quality-of-life win for users.

### 2.3 Add a CI pipeline
There is no `.github/` workflow. Add one that runs `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, and the frontend `tsc` typecheck on every push. This locks in quality before the codebase grows.

---

## 3. P1 — Correctness bugs in the biology layer

These will silently produce wrong scientific results, which is worse than crashing. Each should get a regression test alongside the fix.

### 3.1 Restriction cut positions are wrong for Type IIS and reverse-strand sites
In `pum-bio/src/restriction.rs`, `simulate_digest` computes every cut as `position + cut_index` regardless of strand. For palindromic enzymes that cut within their site (EcoRI, BamHI) this happens to work, but it is wrong for:

- **Type IIS enzymes** (`BsaI`, `BbsI`, `BsmBI`), which cut *downstream* of an offset recognition site — and on the reverse strand cut on the *other* side. These are essential for Golden Gate, which is on the roadmap.
- **Reverse-strand matches** of any non-palindromic enzyme: the cut index is measured from the wrong end.

Additionally, the `overhang` field on `RestrictionEnzyme` is stored but never used, so `DigestFragment`s carry no overhang/sticky-end information. Fix the cut math to be strand-aware and represent overhangs in fragments (this is a prerequisite for any cloning simulation later).

### 3.2 No IUPAC/degenerate base matching
`find_sites` only matches literal `ACGT`. Real recognition sites and real sequences contain ambiguity codes (N, R, Y, W, S, …). Add an IUPAC-aware base comparison so degenerate sites and ambiguous sequence positions match correctly.

### 3.3 GenBank multi-line qualifier continuation can attach to the wrong field
In `pum-io/src/genbank.rs`, `parse_feature_qualifier` appends continuation lines using `fb.qualifiers.iter_mut().last()`. `std::collections::HashMap` has **no defined iteration order**, so a wrapped qualifier value can be appended to an arbitrary qualifier rather than the one it belongs to. Track the "current qualifier key" explicitly (e.g. a field on `FeatureBuilder`) instead of relying on map ordering.

### 3.4 GenBank feature locations are lossy
`is_feature_header_line` requires the line to contain `..`, so single-base features (`misc_feature  5`) are dropped, and `join(...)` / `order(...)` multi-segment locations are collapsed to a single `min..max` span (silently merging introns/exons or split features). At minimum, document this limitation; better, model compound locations as a list of segments on `Feature`.

### 3.5 ORF finder misses overlapping ORFs and ignores circular topology
`find_orfs` (in `pum-bio/src/orf.rs`) jumps past each stop codon after the first start, so internal in-frame start codons that yield valid alternative ORFs are never reported. It also operates on the linear string only, so ORFs that wrap the origin of a circular plasmid are missed. Decide on the intended semantics (longest-ORF-per-stop vs. all-ORFs) and add circular handling.

---

## 4. P2 — Architecture & tech debt

### 4.1 Two competing undo systems; one is dead code
Undo/redo is implemented twice. `AppState` (in `pum-core/src/project.rs`) uses JSON snapshots and is the one actually wired to the `undo`/`redo` commands. `HistoryLog` (in `history.rs`) maintains its own `undo_stack`/`redo_stack` with `pop_undo`/`pop_redo` that are **never called**. Pick one model: keep `HistoryLog` as the human-readable event log, and either drive undo from it or delete its unused stack machinery.

### 4.2 History logging is inconsistent
`HistoryEvent`s are pushed only by `update_sequence` and `add_feature`. `delete_feature`, `set_topology`, `reverse_complement_sequence`, `insert_sequence`, and `detect_orfs` all mutate state and snapshot, but log nothing — so the History tab tells an incomplete story. Push an event from every mutating command (a small helper would centralize this).

### 4.3 Snapshot-based undo will not scale
Every edit clones the entire `Project` — including the full sequence string — to JSON and pushes it onto an unbounded `Vec`. Fine for a 2.7 kb pUC19, but `PLAN.md` targets megabase references. Cap the snapshot stack (e.g. last N) and, longer term, move to command/diff-based undo.

### 4.4 `reverse_complement` is duplicated three times
It exists in `pum-core/document.rs`, `pum-bio/restriction.rs`, and `pum-bio/orf.rs`, with **inconsistent handling of `N`** (core maps `N→N`, the others fall through `other => other`). `pum-bio` already depends on `pum-core` — delete the two copies and call the canonical one.

### 4.5 `Alphabet` is modeled but unused
`SequenceDocument` carries an `Alphabet` (DNA/RNA/Protein) but all logic assumes DNA. Either enforce/validate it (reject non-DNA where DNA is required) or note it as DNA-only for now.

### 4.6 Avoid panics in commands
`load_sample_puc19` and `run()` use `.expect(...)`, which crashes the app on failure. Return `Result` and surface errors to the UI instead.

### 4.7 Minor frontend duplication
`App.tsx` recomputes GC content in JavaScript via regex, duplicating `SequenceDocument::gc_content()`. Expose and reuse the backend value to keep one source of truth.

---

## 5. P3 — Testing & tooling

Current coverage is **8 tests across 3 files**; `pum-bio` digests, ORFs, FASTA round-trips, and every Tauri command are untested, and there are no frontend tests.

- Add unit tests for digest cut positions (especially the Type IIS / reverse-strand cases from 3.1), ORF detection, and FASTA parse→write→parse round-trips.
- Add GenBank round-trip tests asserting that features and coordinates survive import/export.
- Add a few frontend component tests (Vitest + React Testing Library) for the store reducers and the circular map geometry.
- Wire `clippy`, `rustfmt`, ESLint, and Prettier into the repo and the CI from 2.3.

---

## 6. P4 — Feature direction (aligning with PLAN.md)

Once the foundations above are in place, the highest-value next features, in order:

1. **Manual feature editing** — the UI can delete features but cannot create or edit one. A "add/edit annotation" interaction is table-stakes for an annotation tool and unblocks real use.
2. **Keyboard shortcuts** — `PLAN.md` calls the product "keyboard-first," but there are none yet (undo/redo, tab switching, import/export).
3. **Sticky-end-aware restriction cloning** — builds directly on fixing 3.1; the first real "simulate before you pipette" workflow.
4. **More complete GenBank fidelity** — compound locations (3.4) and richer qualifier round-tripping, since annotation survival is a stated product principle.
5. **Primer design / Tm calculation** and **pairwise alignment** as the next analysis capabilities.

These extend the existing `PLAN.md` roadmap rather than replace it; treat `PLAN.md` as the long-range vision and this document as the near-term execution list.

---

## 7. Suggested sequencing

A practical order that front-loads safety and de-risks future work:

1. Git init + baseline commit, then CI (2.1, 2.3).
2. Project save/open (2.2) — biggest user-visible win, low effort.
3. Fix restriction cut math + IUPAC matching with tests (3.1, 3.2).
4. Fix GenBank qualifier continuation + lossy locations (3.3, 3.4).
5. Consolidate undo/history and dedupe `reverse_complement` (4.1–4.4).
6. Backfill tests and linting (P3).
7. Begin P4 features (manual feature editing first).

Steps 1–2 are roughly a day each; steps 3–5 are the substantive correctness work and deserve careful tests.
