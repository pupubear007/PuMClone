import type { Feature } from "../types";
import { displayFeatures, featureLabel, formatFeatureLocation } from "../utils/features";

interface Props {
  features: Feature[];
  sequenceLength: number;
  selectedId: string | null;
  onSelect: (id: string) => void;
  onDelete: (id: string) => void;
  onAdd: () => void;
  onEdit: (id: string) => void;
}

export function FeatureTable({
  features,
  sequenceLength,
  selectedId,
  onSelect,
  onDelete,
  onAdd,
  onEdit,
}: Props) {
  const sorted = displayFeatures(features);

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between">
        <h3 className="text-sm font-semibold">Annotations</h3>
        <button onClick={onAdd} className="btn-secondary text-xs">
          Add Feature
        </button>
      </div>
      <div className="overflow-auto rounded-lg border border-[var(--border)]">
      <table className="w-full text-left text-sm">
        <thead className="bg-[var(--bg-tertiary)] text-xs uppercase text-[var(--text-secondary)]">
          <tr>
            <th className="px-3 py-2">Label</th>
            <th className="px-3 py-2">Type</th>
            <th className="px-3 py-2">Location</th>
            <th className="px-3 py-2">Strand</th>
            <th className="px-3 py-2">Length</th>
            <th className="px-3 py-2"></th>
          </tr>
        </thead>
        <tbody>
          {sorted.length === 0 ? (
            <tr>
              <td colSpan={6} className="px-3 py-6 text-center text-[var(--text-secondary)]">
                No features annotated. Import a GenBank file or detect ORFs.
              </td>
            </tr>
          ) : (
            sorted.map((f) => (
              <tr
                key={f.id}
                className={`border-t border-[var(--border)] cursor-pointer ${
                  selectedId === f.id ? "bg-[var(--accent)]/10" : "hover:bg-[var(--bg-tertiary)]/50"
                }`}
                onClick={() => onSelect(f.id)}
              >
                <td className="px-3 py-2">
                  <span className="inline-block h-2 w-2 rounded-full mr-2" style={{ background: f.color }} />
                  {featureLabel(f)}
                </td>
                <td className="px-3 py-2 text-[var(--text-secondary)]">{f.feature_type}</td>
                <td className="px-3 py-2 font-mono text-xs">
                  {formatFeatureLocation(f, sequenceLength)}
                </td>
                <td className="px-3 py-2">{f.strand === 1 ? "+" : "−"}</td>
                <td className="px-3 py-2">
                  {f.segments && f.segments.length > 1
                    ? f.segments.reduce((s, seg) => s + (seg.end - seg.start), 0)
                    : f.end - f.start}{" "}
                  bp
                </td>
                <td className="px-3 py-2 space-x-2">
                  <button
                    className="text-xs text-[var(--accent)] hover:underline"
                    onClick={(e) => {
                      e.stopPropagation();
                      onEdit(f.id);
                    }}
                  >
                    Edit
                  </button>
                  <button
                    className="text-xs text-red-400 hover:underline"
                    onClick={(e) => {
                      e.stopPropagation();
                      onDelete(f.id);
                    }}
                  >
                    Delete
                  </button>
                </td>
              </tr>
            ))
          )}
        </tbody>
      </table>
      </div>
    </div>
  );
}