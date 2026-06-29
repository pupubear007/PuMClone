import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import { writeTextFile } from "@tauri-apps/plugin-fs";
import type {
  DigestResult,
  Feature,
  FeatureDraft,
  HistoryEvent,
  Project,
  RestrictionEnzyme,
  RestrictionSite,
  SequenceDocument,
  ViewMode,
} from "./types";

function featureColor(featureType: string): string {
  switch (featureType.toLowerCase()) {
    case "cds":
      return "#4A90D9";
    case "promoter":
      return "#E85D75";
    case "terminator":
      return "#7B68EE";
    case "rep_origin":
    case "origin":
    case "ori":
      return "#F5A623";
    case "misc_feature":
      return "#8B9DC3";
    case "primer_bind":
      return "#50C878";
    case "regulatory":
      return "#FF6B9D";
    default:
      return "#6C8EBF";
  }
}

function draftToFeature(draft: FeatureDraft, existing?: Feature): Feature {
  return {
    id: existing?.id ?? crypto.randomUUID(),
    feature_type: draft.feature_type,
    start: draft.start,
    end: draft.end,
    strand: draft.strand,
    label: draft.label,
    color: existing?.color ?? featureColor(draft.feature_type),
    qualifiers: existing?.qualifiers ?? {},
    segments: existing?.segments ?? [],
  };
}

interface AppStore {
  project: Project | null;
  activeSequenceId: string | null;
  viewMode: ViewMode;
  enzymes: RestrictionEnzyme[];
  selectedEnzymes: string[];
  restrictionSites: RestrictionSite[];
  digestResult: DigestResult | null;
  history: HistoryEvent[];
  canUndo: boolean;
  canRedo: boolean;
  loading: boolean;
  error: string | null;
  rotation: number;
  selectedFeatureId: string | null;
  gcContent: number | null;

  init: () => Promise<void>;
  refreshProject: () => Promise<void>;
  setActiveSequence: (id: string | null) => void;
  setViewMode: (mode: ViewMode) => void;
  setRotation: (rotation: number) => void;
  setSelectedFeature: (id: string | null) => void;
  loadSample: () => Promise<void>;
  importFile: (content: string, format: "genbank" | "fasta") => Promise<void>;
  exportActive: (format: "genbank" | "fasta") => Promise<string | null>;
  removeSequence: (id: string) => Promise<void>;
  toggleTopology: () => Promise<void>;
  reverseComplement: () => Promise<void>;
  detectOrfs: () => Promise<void>;
  toggleEnzyme: (name: string) => void;
  runDigest: (enzymeName: string) => Promise<void>;
  refreshRestrictionSites: () => Promise<void>;
  undo: () => Promise<void>;
  redo: () => Promise<void>;
  deleteFeature: (featureId: string) => Promise<void>;
  addFeature: (draft: FeatureDraft) => Promise<void>;
  updateFeature: (draft: FeatureDraft, featureId: string) => Promise<void>;
  saveProject: () => Promise<void>;
  openProject: (content: string) => Promise<void>;
  refreshStats: () => Promise<void>;
}

const activeSequence = (project: Project | null, id: string | null) =>
  project?.sequences.find((s) => s.id === id) ?? null;

export const useAppStore = create<AppStore>((set, get) => ({
  project: null,
  activeSequenceId: null,
  viewMode: "map",
  enzymes: [],
  selectedEnzymes: ["EcoRI", "BamHI", "HindIII", "XhoI", "NotI"],
  restrictionSites: [],
  digestResult: null,
  history: [],
  canUndo: false,
  canRedo: false,
  loading: false,
  error: null,
  rotation: 0,
  selectedFeatureId: null,
  gcContent: null,

  init: async () => {
    set({ loading: true, error: null });
    try {
      const [project, enzymes, history, canUndo, canRedo] = await Promise.all([
        invoke<Project>("get_project"),
        invoke<RestrictionEnzyme[]>("list_enzymes"),
        invoke<HistoryEvent[]>("get_history"),
        invoke<boolean>("can_undo"),
        invoke<boolean>("can_redo"),
      ]);
      set({
        project,
        enzymes,
        history,
        canUndo,
        canRedo,
        activeSequenceId: project.sequences[0]?.id ?? null,
        loading: false,
      });
      await get().refreshRestrictionSites();
      await get().refreshStats();
    } catch (e) {
      set({ loading: false, error: String(e) });
    }
  },

  refreshProject: async () => {
    const project = await invoke<Project>("get_project");
    const [canUndo, canRedo, history] = await Promise.all([
      invoke<boolean>("can_undo"),
      invoke<boolean>("can_redo"),
      invoke<HistoryEvent[]>("get_history"),
    ]);
    set({ project, canUndo, canRedo, history });
    await get().refreshRestrictionSites();
    await get().refreshStats();
  },

  setActiveSequence: (id) => {
    set({ activeSequenceId: id, selectedFeatureId: null });
    get().refreshStats();
  },
  setViewMode: (mode) => set({ viewMode: mode }),
  setRotation: (rotation) => set({ rotation }),
  setSelectedFeature: (id) => set({ selectedFeatureId: id }),

  loadSample: async () => {
    set({ loading: true });
    try {
      const sample = await invoke<SequenceDocument>("load_sample_puc19");
      const project = await invoke<Project>("add_sequences", { sequences: [sample] });
      set({
        project,
        activeSequenceId: sample.id,
        loading: false,
      });
      await get().refreshProject();
    } catch (e) {
      set({ loading: false, error: String(e) });
    }
  },

  importFile: async (content, format) => {
    set({ loading: true });
    try {
      const result = await invoke<{ sequences: SequenceDocument[] }>("import_text", {
        content,
        format,
      });
      const project = await invoke<Project>("add_sequences", {
        sequences: result.sequences,
      });
      set({
        project,
        activeSequenceId: result.sequences[0]?.id ?? get().activeSequenceId,
        loading: false,
      });
      await get().refreshProject();
    } catch (e) {
      set({ loading: false, error: String(e) });
    }
  },

  exportActive: async (format) => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq) return null;
    return invoke<string>("export_sequence", { document: seq, format });
  },

  removeSequence: async (id) => {
    const project = await invoke<Project>("remove_sequence", { id });
    const activeId =
      get().activeSequenceId === id ? project.sequences[0]?.id ?? null : get().activeSequenceId;
    set({ project, activeSequenceId: activeId });
  },

  toggleTopology: async () => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq) return;
    const topology = seq.topology === "circular" ? "linear" : "circular";
    await invoke("set_topology", { sequenceId: seq.id, topology });
    await get().refreshProject();
  },

  reverseComplement: async () => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq) return;
    await invoke("reverse_complement_sequence", { sequenceId: seq.id });
    await get().refreshProject();
  },

  detectOrfs: async () => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq) return;
    await invoke("detect_orfs", {
      sequenceId: seq.id,
      minLength: 90,
      addAsFeatures: true,
    });
    await get().refreshProject();
  },

  toggleEnzyme: (name) => {
    const selected = get().selectedEnzymes;
    const next = selected.includes(name)
      ? selected.filter((e) => e !== name)
      : [...selected, name];
    set({ selectedEnzymes: next });
    get().refreshRestrictionSites();
  },

  runDigest: async (enzymeName) => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq) return;
    const result = await invoke<DigestResult>("simulate_restriction_digest", {
      sequence: seq.sequence,
      enzymeName,
      topology: seq.topology,
      alphabet: seq.alphabet,
    });
    set({ digestResult: result, viewMode: "enzymes" });
  },

  refreshRestrictionSites: async () => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq || get().selectedEnzymes.length === 0) {
      set({ restrictionSites: [] });
      return;
    }
    const sites = await invoke<RestrictionSite[]>("find_restriction_sites", {
      sequence: seq.sequence,
      enzymeNames: get().selectedEnzymes,
      circular: seq.topology === "circular",
    });
    set({ restrictionSites: sites });
  },

  undo: async () => {
    try {
      const project = await invoke<Project>("undo");
      set({ project, activeSequenceId: project.sequences[0]?.id ?? null });
      await get().refreshRestrictionSites();
      const [canUndo, canRedo] = await Promise.all([
        invoke<boolean>("can_undo"),
        invoke<boolean>("can_redo"),
      ]);
      set({ canUndo, canRedo });
    } catch {
      /* noop */
    }
  },

  redo: async () => {
    try {
      const project = await invoke<Project>("redo");
      set({ project });
      await get().refreshRestrictionSites();
      const [canUndo, canRedo] = await Promise.all([
        invoke<boolean>("can_undo"),
        invoke<boolean>("can_redo"),
      ]);
      set({ canUndo, canRedo });
    } catch {
      /* noop */
    }
  },

  deleteFeature: async (featureId) => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq) return;
    await invoke("delete_feature", { sequenceId: seq.id, featureId });
    await get().refreshProject();
  },

  addFeature: async (draft) => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq) return;
    const feature = draftToFeature(draft);
    await invoke("add_feature", { sequenceId: seq.id, feature });
    await get().refreshProject();
  },

  updateFeature: async (draft, featureId) => {
    const seq = activeSequence(get().project, get().activeSequenceId);
    if (!seq) return;
    const existing = seq.features.find((f) => f.id === featureId);
    const feature = draftToFeature(draft, existing);
    await invoke("update_feature", { sequenceId: seq.id, feature });
    await get().refreshProject();
  },

  saveProject: async () => {
    const content = await invoke<string>("save_project");
    const path = await save({
      filters: [{ name: "PuMClone Project", extensions: ["pum", "json"] }],
      defaultPath: `${get().project?.name ?? "project"}.pum`,
    });
    if (path) await writeTextFile(path, content);
  },

  openProject: async (content) => {
    set({ loading: true });
    try {
      const project = await invoke<Project>("open_project", { content });
      set({
        project,
        activeSequenceId: project.sequences[0]?.id ?? null,
        loading: false,
      });
      await get().refreshProject();
    } catch (e) {
      set({ loading: false, error: String(e) });
    }
  },

  refreshStats: async () => {
    const id = get().activeSequenceId;
    if (!id) {
      set({ gcContent: null });
      return;
    }
    try {
      const stats = await invoke<{ gc_content: number }>("get_sequence_stats", { id });
      set({ gcContent: stats.gc_content });
    } catch {
      set({ gcContent: null });
    }
  },
}));