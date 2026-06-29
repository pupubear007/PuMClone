# PuMClone

A cross-platform molecular biology workbench inspired by SnapGene and Geneious.

**v0.1** delivers plasmid visualization, GenBank/FASTA import/export, feature annotation, restriction enzyme analysis, and ORF detection — with an interactive circular map renderer that improves on static tools like [DnaFeaturesViewer](https://github.com/Edinburgh-Genome-Foundry/DnaFeaturesViewer) (matplotlib-based, export-only).

## Features (v0.1)

- Import/export GenBank and FASTA
- Interactive circular plasmid map (drag to rotate, click features)
- Linear sequence view with feature tracks
- 25 common restriction enzymes with site search and digest simulation
- ORF detection and feature table
- Undo/redo with edit history
- Sample pUC19 plasmid (NCBI M77789.2)

## Quick start

### Prerequisites

- [Node.js](https://nodejs.org/) 20+
- [Rust](https://rustup.rs/) (stable) — required for the Tauri desktop app

PuMClone includes setup scripts that install Rust automatically if it is missing.

### Run in development

```bash
cd apps/desktop
npm install
npm run tauri dev
```

The `tauri` npm script wraps the CLI and puts `cargo` on your `PATH` automatically.

If you prefer the raw Tauri CLI, add Rust to your shell first:

```bash
# macOS (Homebrew rustup)
export PATH="$HOME/.cargo/bin:/opt/homebrew/opt/rustup/bin:$PATH"

# Or install once
cd apps/desktop && npm run setup
```

Add permanently to `~/.zshrc`:

```bash
export PATH="$HOME/.cargo/bin:/opt/homebrew/opt/rustup/bin:$PATH"
```

### Run tests (Rust)

From the repo root (with `cargo` on your PATH):

```bash
cargo test
```

### Web-only UI (no Rust)

To work on the React UI without Tauri:

```bash
cd apps/desktop
npm install
npm run dev
```

Open http://localhost:1420 — import/export buttons need the desktop app.

## Project structure

```
PuMClone/
├── crates/
│   ├── pum-core/     # Document model, project state, history
│   ├── pum-bio/      # Restriction enzymes, ORF finder, digest simulation
│   └── pum-io/       # GenBank and FASTA parsers
├── apps/
│   └── desktop/      # Tauri 2 + React frontend
├── examples/
│   └── pUC19.gb      # Sample plasmid from NCBI
└── PLAN.md           # Full product roadmap
```

## Roadmap

See [PLAN.md](./PLAN.md) for phased development: cloning simulation (Gibson, Golden Gate), primer design, alignment, and NGS analysis.

## License

MIT