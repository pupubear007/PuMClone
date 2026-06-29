import { useMemo, useRef, useState, useEffect } from "react";
import type { RestrictionSite, SequenceDocument } from "../types";
import { assignFeatureRings, featureLabel, featureLength } from "../utils/features";

interface Props {
  sequence: SequenceDocument;
  sites: RestrictionSite[];
  selectedFeatureId: string | null;
  onSelectFeature: (id: string | null) => void;
}

const TRACK_HEIGHT = 22;
const RULER_HEIGHT = 28;
const BASE_WIDTH = 8;
const SEQUENCE_ROW_HEIGHT = 48;

export function LinearView({ sequence, sites, selectedFeatureId, onSelectFeature }: Props) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [viewWidth, setViewWidth] = useState(800);

  const length = sequence.sequence.length;
  const totalWidth = length * BASE_WIDTH;

  const slots = useMemo(
    () => assignFeatureRings(sequence.features, length),
    [sequence.features, length],
  );
  const maxRing = useMemo(
    () => slots.reduce((m, s) => Math.max(m, s.ring), 0),
    [slots],
  );

  const rulerMarks = useMemo(() => {
    const step = length > 2000 ? 500 : length > 800 ? 200 : 100;
    const marks: number[] = [];
    for (let i = 0; i <= length; i += step) marks.push(i);
    return marks;
  }, [length]);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setViewWidth(el.clientWidth));
    ro.observe(el);
    setViewWidth(el.clientWidth);
    return () => ro.disconnect();
  }, []);

  const tracksHeight = (maxRing + 1) * (TRACK_HEIGHT + 4) + 12;

  return (
    <div
      ref={containerRef}
      className="w-full overflow-x-auto rounded-lg border border-[var(--border)] bg-[var(--bg-secondary)]"
    >
      <div
        className="relative"
        style={{
          width: Math.max(totalWidth + 32, viewWidth),
          minHeight: RULER_HEIGHT + tracksHeight + SEQUENCE_ROW_HEIGHT,
        }}
      >
        {/* Ruler */}
        <svg width={totalWidth + 16} height={RULER_HEIGHT} className="block ml-2 mt-2">
          <line x1={0} y1={RULER_HEIGHT - 1} x2={totalWidth} y2={RULER_HEIGHT - 1} stroke="#3d5470" />
          {rulerMarks.map((pos) => (
            <g key={pos}>
              <line
                x1={pos * BASE_WIDTH}
                y1={RULER_HEIGHT - 12}
                x2={pos * BASE_WIDTH}
                y2={RULER_HEIGHT - 1}
                stroke="#4a6080"
                strokeWidth={1}
              />
              <text x={pos * BASE_WIDTH + 2} y={12} fill="#8fa3bf" fontSize={10}>
                {pos + 1}
              </text>
            </g>
          ))}
        </svg>

        {/* Restriction site markers */}
        {sites.map((site, i) => (
          <div
            key={`${site.enzyme}-${site.position}-${i}`}
            className="absolute pointer-events-none"
            style={{
              left: site.position * BASE_WIDTH + 8,
              top: RULER_HEIGHT + 4,
              width: 1,
              height: tracksHeight,
              background: "#fbbf24",
              opacity: 0.75,
            }}
            title={`${site.enzyme} @ ${site.position + 1}`}
          />
        ))}

        {/* Feature tracks */}
        <div className="relative ml-2" style={{ height: tracksHeight, marginTop: 4 }}>
          {slots.map(({ feature, ring }) => {
            const width = Math.max(featureLength(feature, length) * BASE_WIDTH, 3);
            const selected = feature.id === selectedFeatureId;
            const label = featureLabel(feature);
            return (
              <div
                key={feature.id}
                className="absolute rounded-sm cursor-pointer transition-all"
                style={{
                  left: feature.start * BASE_WIDTH,
                  width,
                  height: TRACK_HEIGHT,
                  top: ring * (TRACK_HEIGHT + 4),
                  background: feature.color,
                  opacity: selected ? 1 : 0.85,
                  outline: selected ? "2px solid #fff" : "none",
                  boxShadow: selected ? "0 0 8px rgba(59,158,255,0.45)" : "none",
                }}
                onClick={() => onSelectFeature(feature.id)}
                title={`${label} (${feature.start + 1}..${feature.end}) ${feature.strand > 0 ? "+" : "−"}`}
              >
                {/* Strand arrow */}
                <div
                  className="absolute top-1/2 -translate-y-1/2 w-0 h-0"
                  style={
                    feature.strand > 0
                      ? {
                          right: 2,
                          borderTop: "4px solid transparent",
                          borderBottom: "4px solid transparent",
                          borderLeft: `6px solid rgba(255,255,255,0.9)`,
                        }
                      : {
                          left: 2,
                          borderTop: "4px solid transparent",
                          borderBottom: "4px solid transparent",
                          borderRight: `6px solid rgba(255,255,255,0.9)`,
                        }
                  }
                />
                {width > 48 && (
                  <span className="block truncate px-1.5 text-[10px] font-medium text-white leading-[22px]">
                    {label}
                  </span>
                )}
              </div>
            );
          })}
        </div>

        {/* Sequence row — groups of 10 with position labels */}
        <div className="ml-2 mt-3 pb-4" style={{ width: totalWidth }}>
          {Array.from({ length: Math.ceil(length / 10) }, (_, group) => {
            const start = group * 10;
            const bases = sequence.sequence.slice(start, start + 10);
            return (
              <div
                key={group}
                className="inline-block align-top mr-1 mb-1"
                style={{ width: 10 * BASE_WIDTH }}
              >
                <div className="text-[9px] text-[var(--text-secondary)] mb-0.5 pl-0.5">
                  {start + 1}
                </div>
                <div className="font-mono text-[11px] leading-none flex">
                  {bases.split("").map((base, i) => (
                    <span
                      key={start + i}
                      style={{
                        display: "inline-block",
                        width: BASE_WIDTH,
                        textAlign: "center",
                        color:
                          base === "A"
                            ? "#4ade80"
                            : base === "T"
                              ? "#f87171"
                              : base === "G"
                                ? "#fbbf24"
                                : base === "C"
                                  ? "#60a5fa"
                                  : "#8fa3bf",
                      }}
                    >
                      {base}
                    </span>
                  ))}
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}