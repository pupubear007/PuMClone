# PuMClone — Product & Engineering Plan

> A molecular biology and sequence analysis platform inspired by SnapGene and Geneious.

**Version:** 0.1  
**Date:** June 29, 2026  
**Status:** Draft

---

## Table of Contents

1. [Executive Summary](#1-executive-summary)
2. [Product Vision & Positioning](#2-product-vision--positioning)
3. [Competitive Landscape](#3-competitive-landscape)
4. [Target Users & Jobs-to-be-Done](#4-target-users--jobs-to-be-done)
5. [Feature Scope & Phasing](#5-feature-scope--phasing)
6. [System Architecture](#6-system-architecture)
7. [Technology Stack](#7-technology-stack)
8. [Data Model](#8-data-model)
9. [Core Algorithms & Integrations](#9-core-algorithms--integrations)
10. [UI/UX Design Principles](#10-uiux-design-principles)
11. [File Format Support](#11-file-format-support)
12. [Development Roadmap](#12-development-roadmap)
13. [Team & Resources](#13-team--resources)
14. [Risks & Mitigations](#14-risks--mitigations)
15. [Success Metrics](#15-success-metrics)
16. [Open Questions](#16-open-questions)

---

## 1. Executive Summary

PuMClone aims to be a modern, cross-platform molecular biology workbench that combines the **cloning-first clarity of SnapGene** with the **broader sequence analysis depth of Geneious** — delivered as a fast, extensible desktop + web application with optional cloud collaboration.

The product will be built in **phases**, starting with the highest-value, lowest-complexity features (sequence viewing, annotation, restriction analysis, and plasmid maps) and progressively adding cloning simulation, alignment, primer design, and NGS workflows.

**Strategic differentiators:**

- Open, inspectable file formats (no proprietary lock-in)
- Real-time collaborative editing (web-native)
- Plugin / workflow API for labs and tool builders
- Transparent algorithm choices (show which tool ran and with what parameters)
- Modern UX: keyboard-first, dark mode, responsive plasmid maps at any zoom level

---

## 2. Product Vision & Positioning

### Vision

> Every molecular biologist can plan, simulate, document, and verify DNA constructs in one place — with full reproducibility of every edit and every cloning step.

### Positioning Matrix

| Dimension | SnapGene | Geneious | **PuMClone (target)** |
|-----------|----------|----------|------------------------|
| Primary focus | Cloning simulation & plasmid maps | Full bioinformatics suite | Cloning-first, analysis-capable |
| Learning curve | Very low | Moderate–high | Low entry, depth on demand |
| NGS / phylogenetics | Limited | Extensive | Phase 3+ |
| Collaboration | File sharing | Geneious Cloud | Native real-time + export |
| Extensibility | Closed | Plugin API | Open plugin SDK from Phase 2 |
| Pricing model | Per-seat license | Per-seat license | TBD (open-core or SaaS) |

### Product Principles

1. **Simulate before you pipette** — every cloning operation produces a verifiable, documented product sequence.
2. **History is data** — every edit is an event in an immutable log, not an overwritten file.
3. **Annotations travel with sequence** — features, primers, and metadata survive import/export round-trips.
4. **Algorithms are pluggable** — MAFFT today, another aligner tomorrow; users choose.
5. **Performance at scale** — browse megabase references; edit kilobase constructs without lag.

---

## 3. Competitive Landscape

### SnapGene — strengths to match

- Circular/linear plasmid map with rich feature layers
- One-click cloning wizards (restriction, Gibson, Golden Gate, Gateway, TOPO, etc.)
- Graphical cloning history embedded in documents
- Agarose gel simulation
- Automatic feature annotation from curated databases
- `.dna` format interoperability (import at minimum)

### Geneious — strengths to match (later phases)

- Sanger trace assembly and contig editing
- NGS pre-processing, mapping, variant calling
- Phylogenetic tree building
- BLAST / NCBI integration
- Visual workflow automation
- CRISPR guide design

### Open-source & web references

| Project | Relevance |
|---------|-----------|
| [ApE](https://jorgensen.biology.utah.edu/wayned/ape/) | Lightweight plasmid editor; UX reference |
| [Vector Editor (JBEI)](https://github.com/JBEI/vectoreditor) | Web-based plasmid editor architecture |
| [PlasCAD](https://github.com/David-OConnor/plascad) | Rust/WASM plasmid CAD concepts |
| [BioJS](https://biojs.net/) | Sequence rendering components |
| [Biopython](https://biopython.org/) | Restriction, translation, IO |
| [seqviz](https://github.com/Lattice-Automation/seqviz) | React plasmid/sequence viewer |

---

## 4. Target Users & Jobs-to-be-Done

### Primary personas

| Persona | Role | Top jobs |
|---------|------|----------|
| **Grad student cloner** | Designs expression vectors weekly | Plan Gibson assembly, check reading frame, export map for notebook |
| **Lab manager** | Maintains shared plasmid library | Organize constructs, search features, version history, share with lab |
| **Core facility bioinformatician** | Validates client sequencing | Align Sanger reads to reference, call variants, batch validate plasmids |
| **Industry scientist** | High-throughput construct design | Batch cloning, codon optimization, audit trail for regulatory docs |

### Critical user journeys (MVP)

1. **Import plasmid → annotate → export annotated GenBank**
2. **Restriction digest simulation → agarose gel preview → export fragment table**
3. **Gibson assembly wizard → validate junctions → save product with history**
4. **Design PCR primers → check off-target binding → export primer list**
5. **Align sequencing reads to simulated construct → confirm clone**

---

## 5. Feature Scope & Phasing

### Phase 0 — Foundation (Weeks 1–4)

| Feature | Priority | Notes |
|---------|----------|-------|
| Project workspace (folders, search) | P0 | Local-first SQLite index |
| Sequence import/export (FASTA, GenBank) | P0 | Round-trip annotations |
| Linear & circular sequence viewer | P0 | Pan, zoom, reverse complement |
| Feature annotation (create, edit, auto-detect ORFs) | P0 | Color-coded layers |
| Circular plasmid map renderer | P0 | SVG/Canvas, interactive |
| Restriction enzyme analysis | P0 | REBASE integration, custom enzymes |
| Basic sequence editing (insert, delete, replace) | P0 | With undo/redo |
| Edit history log | P0 | Event-sourced mutations |

### Phase 1 — Cloning Workbench (Weeks 5–12)

| Feature | Priority | Notes |
|---------|----------|-------|
| Restriction cloning simulation | P0 | Digest, ligate, recircularize |
| Gibson / HiFi assembly simulation | P0 | Overlap detection, junction validation |
| Golden Gate assembly | P1 | Type IIS enzyme support |
| Gateway cloning | P2 | BP/LR reactions |
| PCR simulation | P0 | Primer binding, product length |
| Primer design (basic) | P0 | Tm, GC%, hairpin screening |
| Agarose gel simulation | P1 | MW markers, multi-lane |
| Cloning history visualization | P0 | Parent → child lineage graph |
| Codon optimization / back-translation | P2 | Standard genetic codes |
| SnapGene `.dna` import | P1 | Parse annotations where possible |

### Phase 2 — Analysis & Collaboration (Weeks 13–24)

| Feature | Priority | Notes |
|---------|----------|-------|
| Pairwise & multiple sequence alignment | P0 | MAFFT, MUSCLE via CLI wrappers |
| Align reads to reference (Sanger) | P0 | Contig assembly (CAP3/minimap2) |
| Primer database & specificity search | P1 | Genome-wide off-target scan |
| CRISPR site finder & gRNA design | P2 | PAM scoring |
| Plugin / extension API | P1 | WASM or Python sandbox |
| Cloud sync & real-time collaboration | P1 | CRDT or OT on sequence edits |
| Batch operations (multi-file digest, etc.) | P1 | Job queue with progress |
| Command-line interface | P2 | Headless automation for HPC |

### Phase 3 — Advanced Bioinformatics (Weeks 25–40)

| Feature | Priority | Notes |
|---------|----------|-------|
| NGS read import (FASTQ) | P1 | Trimming, QC reports |
| Reference mapping (short reads) | P2 | Bowtie2 / minimap2 |
| Variant calling & visualization | P2 | VCF sync with genome view |
| Phylogenetic tree building | P2 | RAxML / IQ-TREE wrapper |
| BLAST (local + NCBI) | P1 | Annotate by similarity |
| Automated visual workflows | P2 | DAG editor |
| RNA-seq expression (basic) | P3 | Count matrix, volcano plot |

### Explicitly out of scope (v1)

- Full LIMS / ELN replacement
- Protein structure prediction (AlphaFold integration — future)
- Real-time lab instrument control
- GMP/21 CFR Part 11 compliance (enterprise tier later)

---

## 6. System Architecture

### High-level diagram

```
┌─────────────────────────────────────────────────────────────────────┐
│                         Client Applications                          │
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐ │
│  │  Desktop (Tauri) │  │   Web (Browser)  │  │       CLI        │ │
│  └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘ │
│           └─────────────────────┼─────────────────────┘           │
│                                 ▼                                  │
│                    ┌────────────────────────┐                      │
│                    │   UI Layer (React)     │                      │
│                    │  Maps · Editors · Wizards                     │
│                    └────────────┬───────────┘                      │
│                                 ▼                                  │
│                    ┌────────────────────────┐                      │
│                    │   Application Core       │                      │
│                    │  (TypeScript + Rust)   │                      │
│                    │  · Document model      │                      │
│                    │  · Command bus         │                      │
│                    │  · History / undo      │                      │
│                    └────────────┬───────────┘                      │
│                                 ▼                                  │
│         ┌───────────────────────┼───────────────────────┐          │
│         ▼                       ▼                       ▼          │
│  ┌─────────────┐        ┌─────────────┐        ┌─────────────┐    │
│  │  Bio Engine │        │  Persistence │        │  Job Runner │    │
│  │  (Rust)     │        │  SQLite + FS │        │  (local)    │    │
│  │  · digest   │        │  · projects  │        │  · align    │    │
│  │  · assembly │        │  · index     │        │  · blast    │    │
│  │  · translate│        │  · blobs     │        │  · NGS      │    │
│  └─────────────┘        └─────────────┘        └─────────────┘    │
└─────────────────────────────────────────────────────────────────────┘
                                 │
                    (Phase 2+)   ▼
                    ┌────────────────────────┐
                    │   Cloud Services       │
                    │  · Auth · Sync · Share │
                    │  · Plugin registry     │
                    └────────────────────────┘
```

### Architectural decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Core bioinformatics | **Rust** library (`pum-bio`) | Speed, WASM portability, safe concurrency |
| UI framework | **React + TypeScript** | Rich ecosystem for scientific UIs |
| Desktop shell | **Tauri 2** | Small binary, Rust backend, cross-platform |
| State management | **Zustand + event log** | Simple; history replay for undo |
| Persistence | **SQLite + flat files** | Portable projects; Git-friendly exports |
| Heavy algorithms | **Bundled binaries + job queue** | Wrap MAFFT, BLAST, etc. without reimplementing |
| Rendering | **Canvas (sequence) + SVG (maps)** | Performance + export quality |

### Module boundaries

```
pum-core/          # Document model, commands, history, project I/O
pum-bio/           # Pure Rust: sequences, features, enzymes, cloning sim
pum-render/        # Map layout, sequence ruler, gel bands
pum-io/            # GenBank, FASTA, SnapGene parsers
pum-jobs/          # Async pipeline runner, progress events
pum-plugins/       # Extension host (Phase 2)
apps/desktop/      # Tauri shell
apps/web/          # Optional web client (Phase 2)
packages/ui/       # Shared React components
```

---

## 7. Technology Stack

### Recommended stack (MVP)

| Layer | Technology |
|-------|------------|
| Language (core) | Rust 1.8x |
| Language (UI) | TypeScript 5.x |
| Desktop | Tauri 2 |
| Frontend | React 19, Vite, Tailwind CSS |
| Sequence/map viz | Custom renderer + D3 (scales/layout) |
| Database | SQLite (rusqlite) |
| Testing | Vitest (TS), cargo test (Rust), Playwright (E2E) |
| CI/CD | GitHub Actions |
| Packaging | Tauri bundler (dmg, msi, deb, AppImage) |

### External tool dependencies (wrapped, not forked)

| Tool | Use |
|------|-----|
| REBASE | Restriction enzyme database |
| MAFFT / MUSCLE / Clustal Omega | Multiple alignment |
| minimap2 + samtools | Read mapping |
| BLAST+ | Similarity search |
| Primer3 | Primer design |
| CAP3 or abpoa | Sanger contig assembly |
| BioPython (optional) | Rapid prototyping / validation scripts |

---

## 8. Data Model

### Core entities

```typescript
// Conceptual schema — implementation in Rust with TS bindings

interface Project {
  id: string;
  name: string;
  createdAt: Date;
  sequences: SequenceDocument[];
  folders: Folder[];
  enzymeSets: EnzymeSet[];
  primerLibrary: Primer[];
}

interface SequenceDocument {
  id: string;
  name: string;
  topology: "linear" | "circular";
  alphabet: "dna" | "rna" | "protein";
  sequence: string;                    // or chunked for large refs
  features: Feature[];
  primers: PrimerBinding[];
  history: HistoryEvent[];             // event-sourced edits
  metadata: Record<string, string>;
  parentId?: string;                   // cloning lineage
  cloningOperation?: CloningOperation;
}

interface Feature {
  id: string;
  type: string;                        // CDS, promoter, ori, etc.
  start: number;                       // 0-based, inclusive
  end: number;                         // exclusive; wrap-aware if circular
  strand: 1 | -1;
  label: string;
  color: string;
  qualifiers: Record<string, string>;  // GenBank-compatible
  translation?: string;
}

interface HistoryEvent {
  id: string;
  timestamp: Date;
  command: string;                     // e.g. "gibson_assembly"
  inputs: string[];                    // parent sequence IDs
  parameters: object;
  resultSnapshot: string;              // hash or diff
  author?: string;
}

interface CloningOperation {
  type: "restriction" | "gibson" | "golden_gate" | "pcr" | "gateway" | ...;
  fragments: Fragment[];
  enzymes?: string[];
  primers?: string[];
  notes: string;
}
```

### Storage layout

```
MyProject.pum/
├── project.json              # manifest, settings
├── index.db                  # SQLite: search index, metadata
├── sequences/
│   ├── {uuid}.json           # annotations + history
│   └── {uuid}.seq            # raw sequence (or .2bit compressed)
├── imports/                  # original uploaded files
└── exports/
```

### History & undo model

- All edits are **commands** appended to an event log.
- Undo = apply inverse command or rewind pointer (persistent undo stack).
- Cloning creates a **new document** with `parentId` linkage; parents are never mutated.
- History view renders the DAG of derived constructs.

---

## 9. Core Algorithms & Integrations

### Must implement natively (Rust)

| Algorithm | Description |
|-----------|-------------|
| Restriction site search | Circular wrap-aware scanning |
| Fragment calculation | Digest products with partial cuts |
| Primer binding | 3' end anchoring, mismatch tolerance |
| ORF finder | All six frames, start/stop codons |
| Gibson overlap check | 15–40 bp homology validation |
| Golden Gate part extraction | Type IIS cut site logic |
| Melting temperature | Nearest-neighbor (SantaLucia) |
| Codon usage optimization | Target organism frequency tables |
| Gel migration model | Empirical ladder → fragment mobility |

### Delegate to external binaries

| Task | Tool | Interface |
|------|------|-----------|
| Multiple alignment | MAFFT | stdin FASTA → stdout |
| Pairwise alignment | parasail / needleman-wunsch (native) | — |
| Read mapping | minimap2 | subprocess + SAM parse |
| BLAST | blastn/blastp | XML/JSON output parse |
| Primer design (advanced) | Primer3 | Boulder IO format |
| Contig assembly | CAP3 / hifiasm (context-dependent) | file-based |

### Validation strategy

- Golden test cases from published cloning examples (Addgene plasmid sequences).
- Cross-validate restriction digest output against Biopython on 100+ plasmids.
- Gibson simulation vs manual in silico assembly spot checks.

---

## 10. UI/UX Design Principles

### Layout (inspired by SnapGene)

```
┌────────────────────────────────────────────────────────────────┐
│  File  Edit  Sequence  Cloning  Analyze  Tools          [🔍]  │
├──────────────┬─────────────────────────────────────────────────┤
│              │  [Map] [Sequence] [Enzymes] [Primers] [History]   │
│  Project     ├─────────────────────────────────────────────────┤
│  Tree        │                                                 │
│              │         Circular Plasmid Map                    │
│  📁 Project  │              (interactive)                    │
│   📄 pUC19   │                                                 │
│   📄 MyVec   │                                                 │
│              ├─────────────────────────────────────────────────┤
│              │  Feature table / enzyme list / properties     │
├──────────────┴─────────────────────────────────────────────────┤
│  Status: 5,421 bp · circular · 12 features · last saved 2m ago │
└────────────────────────────────────────────────────────────────┘
```

### UX requirements

- **Sub-100ms** map re-render on zoom for plasmids up to 50 kb
- **Keyboard shortcuts** for navigation (`Ctrl+F` search, `Ctrl+Z` undo, `R` reverse complement)
- **Contextual right-click** on features (edit, delete, extract, design primer toward)
- **Wizard pattern** for cloning (step-by-step with live preview)
- **Destructive action guards** (confirm before deleting features or clearing history)
- **Accessible color palette** (colorblind-safe feature colors)
- **Export** map as PNG/SVG, sequence as GenBank/FASTA

---

## 11. File Format Support

### Import (prioritized)

| Format | Phase | Notes |
|--------|-------|-------|
| GenBank (.gb, .gbk) | 0 | Primary interchange format |
| FASTA (.fa, .fna) | 0 | Sequence only |
| SnapGene (.dna) | 1 | Binary/XML; reverse-engineer or license |
| FASTQ (.fq, .fastq) | 3 | NGS reads |
| ABI (.ab1) | 2 | Sanger traces |
| SAM/BAM | 3 | Aligned reads |
| CSV / Excel | 2 | Primer tables, metadata bulk import |

### Export

| Format | Phase |
|--------|-------|
| GenBank | 0 |
| FASTA | 0 |
| PNG / SVG (map image) | 0 |
| PDF (report with map + history) | 1 |
| JSON (PuMClone native) | 0 |
| FASTA (primers) | 1 |

---

## 12. Development Roadmap

### Milestone overview

```
2026 Q3          Q4              2027 Q1         Q2
│                │               │               │
├─ M0: Alpha ───┤               │               │
│  Viewer+RE     ├─ M1: Beta ───┤               │
│                │  Cloning suite├─ M2: GA ──────┤
│                │               │  Align+primer ├─ M3: NGS ──►
```

### M0 — Alpha (Month 1–2)

**Goal:** Internal dogfood — view and annotate plasmids.

- [ ] Repo scaffolding (Tauri + Rust workspace + React)
- [ ] GenBank/FASTA import with feature rendering
- [ ] Circular plasmid map (zoom, rotate, feature click)
- [ ] Linear sequence editor with feature tracks
- [ ] Restriction enzyme analysis + fragment table
- [ ] Undo/redo + history event log
- [ ] macOS desktop build

**Exit criteria:** Team imports 10 Addgene plasmids, annotates, simulates EcoRI digest, exports GenBank.

### M1 — Beta (Month 3–4)

**Goal:** Cloning simulation usable by external pilot labs.

- [ ] Restriction cloning wizard
- [ ] Gibson / HiFi assembly wizard
- [ ] PCR simulation
- [ ] Basic primer design
- [ ] Cloning lineage history view
- [ ] Agarose gel simulation
- [ ] Windows + Linux builds
- [ ] User documentation (quick-start guide)

**Exit criteria:** 3 pilot labs complete a full cloning design without support.

### M2 — General Availability (Month 5–6)

**Goal:** Public launch as cloning workbench.

- [ ] Golden Gate simulation
- [ ] Pairwise + multiple alignment (MAFFT)
- [ ] Sanger read alignment to reference
- [ ] Primer library + off-target check
- [ ] SnapGene import (best effort)
- [ ] Plugin API v0 (read-only extensions)
- [ ] Auto-update + crash reporting

**Exit criteria:** 100 active users, < 5 critical bugs/month, NPS ≥ 30.

### M3 — Analysis Expansion (Month 7–10)

- [ ] BLAST integration
- [ ] CRISPR design tools
- [ ] Cloud project sync
- [ ] Real-time collaboration (beta)
- [ ] NGS FASTQ import + QC
- [ ] CLI for batch validation

---

## 13. Team & Resources

### Minimum viable team

| Role | FTE | Responsibility |
|------|-----|----------------|
| Tech lead / Rust engineer | 1.0 | Core engine, architecture |
| Frontend engineer | 1.0 | Maps, editors, wizards |
| Computational biologist | 0.5 | Algorithm validation, test cases |
| Designer (contract) | 0.25 | UI system, icons, onboarding |
| Product / PM | 0.5 | Roadmap, user research |

### Estimated effort by phase

| Phase | Engineering months | Calendar time (2–3 FTE) |
|-------|-------------------|-------------------------|
| Phase 0 | 4–6 | 6–8 weeks |
| Phase 1 | 8–12 | 10–14 weeks |
| Phase 2 | 16–24 | 5–7 months |
| Phase 3 | 24–36 | 8–12 months |

### Infrastructure costs (early stage)

- GitHub / CI: free tier
- Code signing (Apple + Microsoft): ~$500/year
- Crash analytics (Sentry): free tier
- Cloud (Phase 2+): ~$200–500/month at 1k users

---

## 14. Risks & Mitigations

| Risk | Impact | Likelihood | Mitigation |
|------|--------|------------|------------|
| SnapGene `.dna` format is proprietary | Import gaps | High | Support GenBank/FASTA first; pursue interoperability |
| Algorithm correctness bugs | User trust loss | Medium | Golden tests, biologist review, clear "simulation" disclaimers |
| Performance on large sequences | Poor UX | Medium | Chunked storage, virtual scrolling, WASM/Rust core |
| Scope creep into full Geneious | Delayed launch | High | Strict phase gates; cloning-first MVP |
| Bioinformatics binary licensing (BLAST, MAFFT) | Distribution issues | Low | Bundle with attribution; allow user-provided paths |
| Regulatory / IP around enzyme vendors | Data stale | Low | Ship REBASE snapshot; user-updatable DB |
| Solo/small team burnout | Schedule slip | Medium | Ruthless prioritization; ship M0 fast |

---

## 15. Success Metrics

### Product metrics

| Metric | M1 target | M2 target |
|--------|-----------|-----------|
| Weekly active users | 20 | 200 |
| Constructs created/week | 50 | 500 |
| Cloning simulations/week | 30 | 300 |
| Import success rate (GenBank) | 95% | 99% |
| Crash-free sessions | 98% | 99.5% |
| Time to first plasmid map | < 2 min | < 1 min |

### Quality metrics

- 100% parity on restriction digest vs Biopython reference suite
- Gibson junction validation: zero false positives on benchmark set
- All P0 features covered by E2E tests

---

## 16. Open Questions

Decisions needed before implementation starts:

1. **Business model:** Open-source (MIT) vs open-core vs paid desktop license?
2. **Primary platform:** Desktop-first or web-first?
3. **Collaboration:** Real-time multi-user in v1 or defer to Phase 2?
4. **SnapGene compatibility:** Invest in `.dna` parser or rely on GenBank exchange?
5. **Name:** Keep "PuMClone" or rebrand for broader Geneious-like scope?
6. **Compliance:** Any target market requiring audit trails (biotech/pharma)?

---

## Appendix A — First Sprint Backlog

Week 1 concrete tasks to begin implementation:

1. Initialize Cargo workspace (`pum-core`, `pum-bio`, `pum-io`)
2. Initialize Tauri 2 + React + TypeScript app
3. Implement `Sequence` and `Feature` types with circular coordinate math
4. GenBank parser (features, qualifiers, topology)
5. Circular map layout algorithm (angular feature placement)
6. Canvas plasmid renderer with zoom/pan
7. REBASE enzyme DB loader + site scanner
8. SQLite project index schema
9. Basic E2E test: import → render → export round-trip

## Appendix B — Reference Links

- [SnapGene Features](https://www.snapgene.com/features)
- [Geneious Prime Features](https://www.geneious.com/features/prime)
- [REBASE](http://rebase.neb.com/rebase/rebase.html)
- [GenBank Format](https://www.ncbi.nlm.nih.gov/Sitemap/samplerecord.html)
- [Lattice seqviz](https://github.com/Lattice-Automation/seqviz)
- [Tauri](https://tauri.app/)
- [Biopython](https://biopython.org/)

---

*This document is a living plan. Update version and changelog as decisions are made.*