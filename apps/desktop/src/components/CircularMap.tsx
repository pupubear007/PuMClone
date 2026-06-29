import { useMemo } from "react";
import type { RestrictionSite, SequenceDocument } from "../types";
import { assignFeatureRings, featureLabel, featureLength } from "../utils/features";

interface Props {
  sequence: SequenceDocument;
  sites: RestrictionSite[];
  rotation: number;
  selectedFeatureId: string | null;
  onSelectFeature: (id: string | null) => void;
  onRotate: (rotation: number) => void;
}

const SIZE = 560;
const CX = SIZE / 2;
const CY = SIZE / 2;
const BACKBONE_R = 100;
const TRACK_INNER = 118;
const TRACK_HEIGHT = 18;
const TRACK_GAP = 4;

function polar(cx: number, cy: number, r: number, deg: number) {
  const rad = ((deg - 90) * Math.PI) / 180;
  return { x: cx + r * Math.cos(rad), y: cy + r * Math.sin(rad) };
}

/** Donut slice from startDeg to endDeg (degrees, clockwise) */
function annularSlice(
  cx: number,
  cy: number,
  r0: number,
  r1: number,
  startDeg: number,
  endDeg: number,
) {
  const sweep = Math.max(endDeg - startDeg, 0.4);
  const large = sweep > 180 ? 1 : 0;
  const p0 = polar(cx, cy, r1, startDeg);
  const p1 = polar(cx, cy, r1, endDeg);
  const p2 = polar(cx, cy, r0, endDeg);
  const p3 = polar(cx, cy, r0, startDeg);
  return [
    `M ${p0.x} ${p0.y}`,
    `A ${r1} ${r1} 0 ${large} 1 ${p1.x} ${p1.y}`,
    `L ${p2.x} ${p2.y}`,
    `A ${r0} ${r0} 0 ${large} 0 ${p3.x} ${p3.y}`,
    "Z",
  ].join(" ");
}

function posToDeg(pos: number, length: number, rotation: number) {
  return (pos / length) * 360 + rotation;
}

function arrowHead(
  cx: number,
  cy: number,
  rMid: number,
  deg: number,
  strand: number,
  color: string,
) {
  const tip = polar(cx, cy, rMid, deg);
  const left = polar(cx, cy, rMid - 6, deg + (strand > 0 ? -10 : 10));
  const right = polar(cx, cy, rMid - 6, deg + (strand > 0 ? 10 : -10));
  return (
    <polygon
      points={`${tip.x},${tip.y} ${left.x},${left.y} ${right.x},${right.y}`}
      fill={color}
      opacity={0.95}
    />
  );
}

export function CircularMap({
  sequence,
  sites,
  rotation,
  selectedFeatureId,
  onSelectFeature,
  onRotate,
}: Props) {
  const length = sequence.sequence.length;
  const slots = useMemo(
    () => assignFeatureRings(sequence.features, length),
    [sequence.features, length],
  );
  const maxRing = useMemo(
    () => slots.reduce((m, s) => Math.max(m, s.ring), 0),
    [slots],
  );

  const ticks = useMemo(() => {
    const step = length > 2000 ? 500 : 250;
    const items: number[] = [];
    for (let i = 0; i <= length; i += step) items.push(i);
    return items;
  }, [length]);

  const outerR = TRACK_INNER + (maxRing + 1) * (TRACK_HEIGHT + TRACK_GAP) + 24;

  return (
    <div className="flex flex-col items-center gap-4">
      <svg
        width={SIZE}
        height={SIZE}
        viewBox={`0 0 ${SIZE} ${SIZE}`}
        className="select-none"
        onMouseDown={(e) => {
          if (e.button !== 0) return;
          const startX = e.clientX;
          const startRot = rotation;
          const onMove = (ev: MouseEvent) => onRotate(startRot + (ev.clientX - startX) * 0.4);
          const onUp = () => {
            window.removeEventListener("mousemove", onMove);
            window.removeEventListener("mouseup", onUp);
          };
          window.addEventListener("mousemove", onMove);
          window.addEventListener("mouseup", onUp);
        }}
      >
        {/* Backbone circle */}
        <circle
          cx={CX}
          cy={CY}
          r={BACKBONE_R}
          fill="#1a2332"
          stroke="#3d5470"
          strokeWidth={2}
        />

        {/* Scale ticks on backbone */}
        {ticks.map((pos) => {
          const deg = posToDeg(pos, length, rotation);
          const a = polar(CX, CY, BACKBONE_R - 4, deg);
          const b = polar(CX, CY, BACKBONE_R + 4, deg);
          const lbl = polar(CX, CY, BACKBONE_R - 16, deg);
          return (
            <g key={pos}>
              <line x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke="#4a6080" strokeWidth={1} />
              <text
                x={lbl.x}
                y={lbl.y}
                fill="#8fa3bf"
                fontSize={8}
                textAnchor="middle"
                dominantBaseline="middle"
              >
                {pos}
              </text>
            </g>
          );
        })}

        {/* Restriction sites */}
        {sites.map((site, i) => {
          const deg = posToDeg(site.position, length, rotation);
          const a = polar(CX, CY, BACKBONE_R - 8, deg);
          const b = polar(CX, CY, outerR, deg);
          return (
            <line
              key={`${site.enzyme}-${site.position}-${i}`}
              x1={a.x}
              y1={a.y}
              x2={b.x}
              y2={b.y}
              stroke="#fbbf24"
              strokeWidth={1}
              strokeDasharray="2 3"
              opacity={0.7}
            />
          );
        })}

        {/* Feature arcs */}
        {slots.map(({ feature, ring }) => {
          const r0 = TRACK_INNER + ring * (TRACK_HEIGHT + TRACK_GAP);
          const r1 = r0 + TRACK_HEIGHT;
          const span = featureLength(feature, length);
          const startDeg = posToDeg(feature.start, length, rotation);
          const endDeg = startDeg + (span / length) * 360;
          const selected = feature.id === selectedFeatureId;
          const label = featureLabel(feature);
          const midDeg = startDeg + (endDeg - startDeg) / 2;
          const labelR = r1 + 10;
          const labelPos = polar(CX, CY, labelR, midDeg);
          const sweepDeg = endDeg - startDeg;

          return (
            <g
              key={feature.id}
              className="cursor-pointer"
              onClick={(e) => {
                e.stopPropagation();
                onSelectFeature(feature.id);
              }}
            >
              <path
                d={annularSlice(CX, CY, r0, r1, startDeg, endDeg)}
                fill={feature.color}
                stroke={selected ? "#ffffff" : "rgba(0,0,0,0.25)"}
                strokeWidth={selected ? 2 : 0.5}
                opacity={selected ? 1 : 0.88}
              />
              {sweepDeg > 6 &&
                arrowHead(
                  CX,
                  CY,
                  (r0 + r1) / 2,
                  feature.strand > 0 ? endDeg - 2 : startDeg + 2,
                  feature.strand,
                  feature.color,
                )}
              {sweepDeg > 14 && labelR < SIZE / 2 - 4 && (
                <text
                  x={labelPos.x}
                  y={labelPos.y}
                  fill={selected ? "#fff" : "#d0dae8"}
                  fontSize={9}
                  fontWeight={selected ? 600 : 400}
                  textAnchor="middle"
                  dominantBaseline="middle"
                  style={{ pointerEvents: "none" }}
                >
                  {label.length > 16 ? `${label.slice(0, 14)}…` : label}
                </text>
              )}
            </g>
          );
        })}

        <text x={CX} y={CY - 6} fill="#e8edf4" fontSize={13} fontWeight={600} textAnchor="middle">
          {sequence.name}
        </text>
        <text x={CX} y={CY + 10} fill="#8fa3bf" fontSize={10} textAnchor="middle">
          {length.toLocaleString()} bp
        </text>
      </svg>
      <p className="text-xs text-[var(--text-secondary)]">
        Drag to rotate · Click a feature to select · {slots.length} features shown
      </p>
    </div>
  );
}