export type Topology = "linear" | "circular";
export type Strand = 1 | -1;

export interface FeatureSegment {
  start: number;
  end: number;
}

export interface Feature {
  id: string;
  feature_type: string;
  start: number;
  end: number;
  strand: Strand;
  label: string;
  color: string;
  qualifiers: Record<string, string>;
  segments?: FeatureSegment[];
}

export interface SequenceDocument {
  id: string;
  name: string;
  topology: Topology;
  alphabet: "dna" | "rna" | "protein";
  sequence: string;
  features: Feature[];
  metadata: Record<string, string>;
  parent_id?: string | null;
  created_at: string;
  updated_at: string;
}

export interface Project {
  id: string;
  name: string;
  created_at: string;
  sequences: SequenceDocument[];
}

export interface RestrictionEnzyme {
  name: string;
  site: string;
  cut_index_forward: number;
  cut_index_reverse: number;
  reverse_cut_mode: "downstream" | "upstream";
  overhang: number;
}

export interface RestrictionSite {
  enzyme: string;
  position: number;
  strand: number;
  site: string;
}

export interface DigestFragment {
  start: number;
  end: number;
  length: number;
  sequence: string;
  overhang_5: string;
  overhang_length: number;
}

export interface DigestResult {
  enzyme: string;
  fragments: DigestFragment[];
  sites: RestrictionSite[];
}

export interface HistoryEvent {
  id: string;
  timestamp: string;
  command: string;
  description: string;
  sequence_id: string;
  parameters: unknown;
}

export type ViewMode = "map" | "sequence" | "enzymes" | "features" | "history";

export interface FeatureDraft {
  feature_type: string;
  start: number;
  end: number;
  strand: Strand;
  label: string;
}