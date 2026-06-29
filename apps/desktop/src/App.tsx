import { useEffect, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { writeTextFile, readTextFile } from "@tauri-apps/plugin-fs";
import { CircularMap } from "./components/CircularMap";
import { EnzymePanel } from "./components/EnzymePanel";
import { FeatureEditor } from "./components/FeatureEditor";
import { FeatureTable } from "./components/FeatureTable";
import { HistoryPanel } from "./components/HistoryPanel";
import { LinearView } from "./components/LinearView";
import { Sidebar } from "./components/Sidebar";
import { useAppStore } from "./store";
import type { FeatureDraft, ViewMode } from "./types";

const TABS: { id: ViewMode; label: string }[] = [
  { id: "map", label: "Map" },
  { id: "sequence", label: "Sequence" },
  { id: "enzymes", label: "Enzymes" },
  { id: "features", label: "Features" },
  { id: "history", label: "History" },
];

function App() {
  const {
    project,
    activeSequenceId,
    viewMode,
    enzymes,
    selectedEnzymes,
    restrictionSites,
    digestResult,
    history,
    canUndo,
    canRedo,
    loading,
    error,
    rotation,
    selectedFeatureId,
    init,
    setActiveSequence,
    setViewMode,
    setRotation,
    setSelectedFeature,
    loadSample,
    importFile,
    exportActive,
    removeSequence,
    toggleTopology,
    reverseComplement,
    detectOrfs,
    toggleEnzyme,
    runDigest,
    undo,
    redo,
    deleteFeature,
    addFeature,
    updateFeature,
    saveProject,
    openProject,
    gcContent,
  } = useAppStore();

  const [editorOpen, setEditorOpen] = useState(false);
  const [editorMode, setEditorMode] = useState<"create" | "edit">("create");

  useEffect(() => {
    init();
  }, [init]);

  const activeSequence =
    project?.sequences.find((s) => s.id === activeSequenceId) ?? null;

  const handleImport = async () => {
    const path = await open({
      multiple: false,
      filters: [
        { name: "GenBank", extensions: ["gb", "gbk", "genbank"] },
        { name: "FASTA", extensions: ["fa", "fasta", "fna"] },
        { name: "All", extensions: ["*"] },
      ],
    });
    if (!path || typeof path !== "string") return;
    const content = await readTextFile(path);
    const ext = path.split(".").pop()?.toLowerCase();
    const format = ext === "fa" || ext === "fasta" || ext === "fna" ? "fasta" : "genbank";
    await importFile(content, format);
  };

  const handleSaveProject = async () => {
    await saveProject();
  };

  const handleOpenProject = async () => {
    const path = await open({
      multiple: false,
      filters: [{ name: "PuMClone Project", extensions: ["pum", "json"] }],
    });
    if (!path || typeof path !== "string") return;
    const content = await readTextFile(path);
    await openProject(content);
  };

  const handleExport = async () => {
    if (!activeSequence) return;
    const path = await save({
      filters: [
        { name: "GenBank", extensions: ["gb"] },
        { name: "FASTA", extensions: ["fa"] },
      ],
      defaultPath: `${activeSequence.name}.gb`,
    });
    if (!path) return;
    const format = path.endsWith(".fa") || path.endsWith(".fasta") ? "fasta" : "genbank";
    const content = await exportActive(format);
    if (content) await writeTextFile(path, content);
  };

  const cycleTab = (direction: 1 | -1) => {
    const idx = TABS.findIndex((t) => t.id === viewMode);
    const next = TABS[(idx + direction + TABS.length) % TABS.length];
    setViewMode(next.id);
  };

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const mod = e.metaKey || e.ctrlKey;
      if (mod && e.key === "z" && !e.shiftKey) {
        e.preventDefault();
        undo();
      } else if (mod && (e.key === "Z" || (e.key === "z" && e.shiftKey))) {
        e.preventDefault();
        redo();
      } else if (mod && e.key === "s") {
        e.preventDefault();
        handleSaveProject();
      } else if (mod && e.key === "o") {
        e.preventDefault();
        handleOpenProject();
      } else if (mod && e.key === "i") {
        e.preventDefault();
        handleImport();
      } else if (mod && e.key === "e") {
        e.preventDefault();
        handleExport();
      } else if (e.key === "[" && mod) {
        e.preventDefault();
        cycleTab(-1);
      } else if (e.key === "]" && mod) {
        e.preventDefault();
        cycleTab(1);
      } else if (e.key === "n" && mod && activeSequence) {
        e.preventDefault();
        setEditorMode("create");
        setEditorOpen(true);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  const handleFeatureSave = async (draft: FeatureDraft) => {
    if (editorMode === "create") {
      await addFeature(draft);
    } else if (selectedFeatureId) {
      await updateFeature(draft, selectedFeatureId);
    }
    setEditorOpen(false);
  };

  const editingFeature =
    editorMode === "edit" && selectedFeatureId
      ? activeSequence?.features.find((f) => f.id === selectedFeatureId) ?? null
      : null;

  return (
    <div className="flex h-full flex-col">
      <header className="flex items-center gap-2 border-b border-[var(--border)] bg-[var(--bg-secondary)] px-4 py-2">
        <div className="flex items-center gap-2 mr-4">
          <div className="h-7 w-7 rounded-lg bg-gradient-to-br from-[var(--accent)] to-emerald-500 flex items-center justify-center text-xs font-bold">
            Pu
          </div>
          <span className="font-semibold tracking-tight">PuMClone</span>
          <span className="text-xs text-[var(--text-secondary)]">v0.1</span>
        </div>

        <button onClick={handleOpenProject} className="btn-secondary" title="⌘O">
          Open Project
        </button>
        <button onClick={handleSaveProject} className="btn-secondary" title="⌘S">
          Save Project
        </button>
        <button onClick={handleImport} className="btn-secondary" title="⌘I">
          Import
        </button>
        <button onClick={handleExport} className="btn-secondary" disabled={!activeSequence} title="⌘E">
          Export
        </button>
        <button onClick={loadSample} className="btn-secondary">Load pUC19</button>
        <div className="w-px h-6 bg-[var(--border)] mx-1" />
        <button onClick={undo} className="btn-secondary" disabled={!canUndo} title="⌘Z">
          Undo
        </button>
        <button onClick={redo} className="btn-secondary" disabled={!canRedo} title="⌘⇧Z">
          Redo
        </button>
        <div className="w-px h-6 bg-[var(--border)] mx-1" />
        <button onClick={toggleTopology} className="btn-secondary" disabled={!activeSequence}>
          Toggle topology
        </button>
        <button onClick={reverseComplement} className="btn-secondary" disabled={!activeSequence}>
          Rev-comp
        </button>
        <button onClick={detectOrfs} className="btn-secondary" disabled={!activeSequence}>
          Detect ORFs
        </button>

        {activeSequence && gcContent !== null && (
          <div className="ml-auto text-xs text-[var(--text-secondary)]">
            GC {gcContent.toFixed(1)}%
          </div>
        )}
      </header>

      {error && (
        <div className="bg-red-500/10 border-b border-red-500/30 px-4 py-2 text-sm text-red-300">
          {error}
        </div>
      )}

      <div className="flex flex-1 min-h-0">
        <Sidebar
          sequences={project?.sequences ?? []}
          activeId={activeSequenceId}
          onSelect={setActiveSequence}
          onRemove={removeSequence}
        />

        <main className="flex flex-1 flex-col min-w-0">
          {activeSequence ? (
            <>
              <div className="flex gap-1 border-b border-[var(--border)] bg-[var(--bg-secondary)] px-4">
                {TABS.map((tab) => (
                  <button
                    key={tab.id}
                    onClick={() => setViewMode(tab.id)}
                    className={`px-4 py-2.5 text-sm font-medium border-b-2 transition-colors ${
                      viewMode === tab.id
                        ? "border-[var(--accent)] text-[var(--accent)]"
                        : "border-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                    }`}
                  >
                    {tab.label}
                  </button>
                ))}
              </div>

              <div className="flex-1 overflow-auto p-6">
                {viewMode === "map" && activeSequence.topology === "circular" && (
                  <CircularMap
                    sequence={activeSequence}
                    sites={restrictionSites}
                    rotation={rotation}
                    selectedFeatureId={selectedFeatureId}
                    onSelectFeature={setSelectedFeature}
                    onRotate={setRotation}
                  />
                )}
                {viewMode === "map" && activeSequence.topology === "linear" && (
                  <LinearView
                    sequence={activeSequence}
                    sites={restrictionSites}
                    selectedFeatureId={selectedFeatureId}
                    onSelectFeature={setSelectedFeature}
                  />
                )}
                {viewMode === "sequence" && (
                  <LinearView
                    sequence={activeSequence}
                    sites={restrictionSites}
                    selectedFeatureId={selectedFeatureId}
                    onSelectFeature={setSelectedFeature}
                  />
                )}
                {viewMode === "enzymes" && (
                  <EnzymePanel
                    enzymes={enzymes}
                    selected={selectedEnzymes}
                    sites={restrictionSites}
                    digestResult={digestResult}
                    onToggle={toggleEnzyme}
                    onDigest={runDigest}
                  />
                )}
                {viewMode === "features" && (
                  <FeatureTable
                    features={activeSequence.features}
                    sequenceLength={activeSequence.sequence.length}
                    selectedId={selectedFeatureId}
                    onSelect={setSelectedFeature}
                    onDelete={deleteFeature}
                    onAdd={() => {
                      setEditorMode("create");
                      setEditorOpen(true);
                    }}
                    onEdit={(id) => {
                      setSelectedFeature(id);
                      setEditorMode("edit");
                      setEditorOpen(true);
                    }}
                  />
                )}
                {viewMode === "history" && <HistoryPanel events={history} />}
              </div>
            </>
          ) : (
            <div className="flex flex-1 flex-col items-center justify-center gap-4 p-8 text-center">
              <div className="text-4xl">🧬</div>
              <h2 className="text-xl font-semibold">Welcome to PuMClone</h2>
              <p className="max-w-md text-[var(--text-secondary)]">
                A molecular biology workbench for plasmid visualization, annotation, and
                restriction analysis. Import a GenBank file or load the pUC19 sample to begin.
              </p>
              <div className="flex gap-3">
                <button onClick={loadSample} className="btn-primary">Load pUC19 sample</button>
                <button onClick={handleImport} className="btn-secondary">Import file</button>
              </div>
              {loading && <p className="text-sm text-[var(--text-secondary)]">Loading…</p>}
            </div>
          )}
        </main>
      </div>

      <FeatureEditor
        open={editorOpen}
        mode={editorMode}
        sequenceLength={activeSequence?.sequence.length ?? 0}
        initial={editingFeature}
        onSave={handleFeatureSave}
        onClose={() => setEditorOpen(false)}
      />
    </div>
  );
}

export default App;