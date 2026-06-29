import type { Feature } from "../types";

const HIDDEN_TYPES = new Set(["source"]);

/** Features suitable for map/sequence rendering */
export function displayFeatures(features: Feature[]): Feature[] {
  return features
    .filter((f) => !HIDDEN_TYPES.has(f.feature_type))
    .sort((a, b) => a.start - b.start || a.end - b.end);
}

export function featureLength(feature: Feature, seqLength: number): number {
  if (feature.end >= feature.start) {
    return feature.end - feature.start;
  }
  return seqLength - feature.start + feature.end;
}

export function featureLabel(feature: Feature): string {
  if (feature.label && feature.label !== "feature") {
    return feature.label;
  }
  return (
    feature.qualifiers.note ||
    feature.qualifiers.product ||
    feature.qualifiers.gene ||
    feature.feature_type
  );
}

export interface FeatureSlot {
  feature: Feature;
  ring: number;
}

/** Assign non-overlapping layout rings for linear or circular feature tracks */
export function assignFeatureRings(features: Feature[], seqLength: number): FeatureSlot[] {
  const sorted = displayFeatures(features);
  const rings: { start: number; end: number }[][] = [];
  const result: FeatureSlot[] = [];

  for (const feature of sorted) {
    const start = feature.start;
    const end = feature.end >= feature.start ? feature.end : seqLength;
    let ring = 0;

    while (true) {
      if (!rings[ring]) rings[ring] = [];
      const overlaps = rings[ring].some(
        (slot) => !(end <= slot.start || start >= slot.end),
      );
      if (!overlaps) {
        rings[ring].push({ start, end });
        result.push({ feature, ring });
        break;
      }
      ring++;
    }
  }

  return result;
}