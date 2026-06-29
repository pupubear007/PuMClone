import { useEffect, useState } from "react";
import type { Feature, FeatureDraft } from "../types";

const FEATURE_TYPES = [
  "CDS",
  "promoter",
  "terminator",
  "misc_feature",
  "primer_bind",
  "rep_origin",
  "regulatory",
];

interface Props {
  open: boolean;
  mode: "create" | "edit";
  sequenceLength: number;
  initial?: Feature | null;
  onSave: (draft: FeatureDraft) => void;
  onClose: () => void;
}

export function FeatureEditor({ open, mode, sequenceLength, initial, onSave, onClose }: Props) {
  const [draft, setDraft] = useState<FeatureDraft>({
    feature_type: "misc_feature",
    start: 0,
    end: Math.min(100, sequenceLength),
    strand: 1,
    label: "",
  });

  useEffect(() => {
    if (!open) return;
    if (initial) {
      setDraft({
        feature_type: initial.feature_type,
        start: initial.start,
        end: initial.end,
        strand: initial.strand,
        label: initial.label,
      });
    } else {
      setDraft({
        feature_type: "misc_feature",
        start: 0,
        end: Math.min(100, sequenceLength),
        strand: 1,
        label: "",
      });
    }
  }, [open, initial, sequenceLength]);

  if (!open) return null;

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const start = Math.max(0, Math.min(draft.start, sequenceLength));
    const end = Math.max(0, Math.min(draft.end, sequenceLength));
    onSave({ ...draft, start, end, label: draft.label.trim() || "feature" });
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
      <form
        onSubmit={handleSubmit}
        className="w-full max-w-md rounded-lg border border-[var(--border)] bg-[var(--bg-secondary)] p-5 shadow-xl"
      >
        <h3 className="mb-4 text-lg font-semibold">
          {mode === "create" ? "Add Feature" : "Edit Feature"}
        </h3>

        <div className="space-y-3">
          <label className="block text-sm">
            <span className="text-[var(--text-secondary)]">Label</span>
            <input
              className="mt-1 w-full rounded border border-[var(--border)] bg-[var(--bg-tertiary)] px-3 py-2 text-sm"
              value={draft.label}
              onChange={(e) => setDraft((d) => ({ ...d, label: e.target.value }))}
              placeholder="Feature label"
            />
          </label>

          <label className="block text-sm">
            <span className="text-[var(--text-secondary)]">Type</span>
            <select
              className="mt-1 w-full rounded border border-[var(--border)] bg-[var(--bg-tertiary)] px-3 py-2 text-sm"
              value={draft.feature_type}
              onChange={(e) => setDraft((d) => ({ ...d, feature_type: e.target.value }))}
            >
              {FEATURE_TYPES.map((t) => (
                <option key={t} value={t}>
                  {t}
                </option>
              ))}
            </select>
          </label>

          <div className="grid grid-cols-2 gap-3">
            <label className="block text-sm">
              <span className="text-[var(--text-secondary)]">Start (0-based)</span>
              <input
                type="number"
                min={0}
                max={sequenceLength}
                className="mt-1 w-full rounded border border-[var(--border)] bg-[var(--bg-tertiary)] px-3 py-2 text-sm font-mono"
                value={draft.start}
                onChange={(e) => setDraft((d) => ({ ...d, start: Number(e.target.value) }))}
              />
            </label>
            <label className="block text-sm">
              <span className="text-[var(--text-secondary)]">End (0-based)</span>
              <input
                type="number"
                min={0}
                max={sequenceLength}
                className="mt-1 w-full rounded border border-[var(--border)] bg-[var(--bg-tertiary)] px-3 py-2 text-sm font-mono"
                value={draft.end}
                onChange={(e) => setDraft((d) => ({ ...d, end: Number(e.target.value) }))}
              />
            </label>
          </div>

          <label className="block text-sm">
            <span className="text-[var(--text-secondary)]">Strand</span>
            <select
              className="mt-1 w-full rounded border border-[var(--border)] bg-[var(--bg-tertiary)] px-3 py-2 text-sm"
              value={draft.strand}
              onChange={(e) =>
                setDraft((d) => ({ ...d, strand: Number(e.target.value) as 1 | -1 }))
              }
            >
              <option value={1}>Forward (+)</option>
              <option value={-1}>Reverse (−)</option>
            </select>
          </label>
        </div>

        <div className="mt-5 flex justify-end gap-2">
          <button type="button" onClick={onClose} className="btn-secondary">
            Cancel
          </button>
          <button type="submit" className="btn-primary">
            {mode === "create" ? "Add" : "Save"}
          </button>
        </div>
      </form>
    </div>
  );
}