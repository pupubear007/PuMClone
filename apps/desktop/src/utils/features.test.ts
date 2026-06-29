import { describe, expect, it } from "vitest";
import type { Feature } from "../types";
import {
  assignFeatureRings,
  featureLength,
  featureSegments,
  formatFeatureLocation,
  posToDeg,
} from "./features";

describe("featureSegments", () => {
  it("returns explicit segments when present", () => {
    const f: Feature = {
      id: "1",
      feature_type: "CDS",
      start: 0,
      end: 100,
      strand: 1,
      label: "wrap",
      color: "#000",
      qualifiers: {},
      segments: [
        { start: 80, end: 100 },
        { start: 0, end: 20 },
      ],
    };
    expect(featureSegments(f, 100)).toHaveLength(2);
    expect(featureSegments(f, 100)[0].start).toBe(80);
  });

  it("splits origin-spanning features", () => {
    const f: Feature = {
      id: "2",
      feature_type: "CDS",
      start: 90,
      end: 10,
      strand: 1,
      label: "ori",
      color: "#000",
      qualifiers: {},
    };
    const segs = featureSegments(f, 100);
    expect(segs).toEqual([
      { start: 90, end: 100 },
      { start: 0, end: 10 },
    ]);
  });
});

describe("featureLength", () => {
  it("sums multi-segment lengths", () => {
    const f: Feature = {
      id: "1",
      feature_type: "CDS",
      start: 0,
      end: 100,
      strand: 1,
      label: "wrap",
      color: "#000",
      qualifiers: {},
      segments: [
        { start: 80, end: 100 },
        { start: 0, end: 20 },
      ],
    };
    expect(featureLength(f, 100)).toBe(40);
  });
});

describe("formatFeatureLocation", () => {
  it("formats join segments", () => {
    const f: Feature = {
      id: "1",
      feature_type: "CDS",
      start: 80,
      end: 20,
      strand: 1,
      label: "wrap",
      color: "#000",
      qualifiers: {},
      segments: [
        { start: 79, end: 100 },
        { start: 0, end: 20 },
      ],
    };
    expect(formatFeatureLocation(f, 100)).toBe("80..100, 1..20");
  });
});

describe("assignFeatureRings", () => {
  it("places non-overlapping segments on the same ring", () => {
    const features: Feature[] = [
      {
        id: "a",
        feature_type: "CDS",
        start: 0,
        end: 10,
        strand: 1,
        label: "A",
        color: "#000",
        qualifiers: {},
      },
      {
        id: "b",
        feature_type: "CDS",
        start: 20,
        end: 30,
        strand: 1,
        label: "B",
        color: "#000",
        qualifiers: {},
      },
    ];
    const slots = assignFeatureRings(features, 100);
    expect(slots).toHaveLength(2);
    expect(slots.every((s) => s.ring === 0)).toBe(true);
  });

  it("bumps overlapping segments to a higher ring", () => {
    const features: Feature[] = [
      {
        id: "a",
        feature_type: "CDS",
        start: 0,
        end: 20,
        strand: 1,
        label: "A",
        color: "#000",
        qualifiers: {},
      },
      {
        id: "b",
        feature_type: "CDS",
        start: 10,
        end: 30,
        strand: 1,
        label: "B",
        color: "#000",
        qualifiers: {},
      },
    ];
    const slots = assignFeatureRings(features, 100);
    const rings = new Set(slots.map((s) => s.ring));
    expect(rings.size).toBe(2);
  });
});

describe("posToDeg", () => {
  it("maps position to degrees with rotation", () => {
    expect(posToDeg(0, 100, 0)).toBe(0);
    expect(posToDeg(50, 100, 0)).toBe(180);
    expect(posToDeg(0, 100, 90)).toBe(90);
  });
});