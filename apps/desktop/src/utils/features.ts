import type { Feature, FeatureSegment } from "../types";

const HIDDEN_TYPES = new Set(["source"]);

/** Features suitable for map/sequence rendering */
export function displayFeatures(features: Feature[]): Feature[] {
  return features
    .filter((f) => !HIDDEN_TYPES.has(f.feature_type))
    .sort((a, b) => a.start - b.start || a.end - b.end);
}

export function featureSegments(feature: Feature, seqLength: number): FeatureSegment[] {
  if (feature.segments && feature.segments.length > 0) {
    return feature.segments;
  }
  if (feature.end >= feature.start) {
    return [{ start: feature.start, end: feature.end }];
  }
  return [
    { start: feature.start, end: seqLength },
    { start: 0, end: feature.end },
  ];
}

export function featureLength(feature: Feature, seqLength: number): number {
  return featureSegments(feature, seqLength).reduce(
    (sum, seg) => sum + (seg.end - seg.start),
    0,
  );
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

export function formatFeatureLocation(feature: Feature, seqLength: number): string {
  const segs = featureSegments(feature, seqLength);
  if (segs.length === 1) {
    return `${segs[0].start + 1}..${segs[0].end}`;
  }
  return segs.map((s) => `${s.start + 1}..${s.end}`).join(", ");
}

export interface FeatureSlot {
  feature: Feature;
  segment: FeatureSegment;
  ring: number;
}

function segmentsOverlap(a: FeatureSegment, b: FeatureSegment): boolean {
  return !(a.end <= b.start || a.start >= b.end);
}

/** Assign non-overlapping layout rings for linear or circular feature tracks */
export function assignFeatureRings(features: Feature[], seqLength: number): FeatureSlot[] {
  const sorted = displayFeatures(features);
  const rings: FeatureSegment[][] = [];
  const result: FeatureSlot[] = [];

  for (const feature of sorted) {
    for (const segment of featureSegments(feature, seqLength)) {
      let ring = 0;
      while (true) {
        if (!rings[ring]) rings[ring] = [];
        const overlaps = rings[ring].some((slot) => segmentsOverlap(slot, segment));
        if (!overlaps) {
          rings[ring].push(segment);
          result.push({ feature, segment, ring });
          break;
        }
        ring++;
      }
    }
  }

  return result;
}

/** Convert sequence position to degrees on a circular map */
export function posToDeg(pos: number, length: number, rotation: number): number {
  return (pos / length) * 360 + rotation;
}