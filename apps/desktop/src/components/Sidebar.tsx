import type { SequenceDocument } from "../types";

interface Props {
  sequences: SequenceDocument[];
  activeId: string | null;
  onSelect: (id: string) => void;
  onRemove: (id: string) => void;
}

export function Sidebar({ sequences, activeId, onSelect, onRemove }: Props) {
  return (
    <aside className="flex w-56 shrink-0 flex-col border-r border-[var(--border)] bg-[var(--bg-secondary)]">
      <div className="border-b border-[var(--border)] px-3 py-3">
        <h2 className="text-xs font-semibold uppercase tracking-wider text-[var(--text-secondary)]">
          Sequences
        </h2>
      </div>
      <div className="flex-1 overflow-y-auto p-2">
        {sequences.length === 0 ? (
          <p className="px-2 py-4 text-xs text-[var(--text-secondary)]">
            No sequences yet. Import a GenBank or FASTA file, or load the pUC19 sample.
          </p>
        ) : (
          sequences.map((seq) => (
            <div
              key={seq.id}
              className={`group mb-1 flex items-center justify-between rounded-md px-2 py-2 cursor-pointer transition-colors ${
                activeId === seq.id
                  ? "bg-[var(--accent)]/20 text-[var(--text-primary)]"
                  : "hover:bg-[var(--bg-tertiary)] text-[var(--text-secondary)]"
              }`}
              onClick={() => onSelect(seq.id)}
            >
              <div className="min-w-0 flex-1">
                <div className="truncate text-sm font-medium">{seq.name}</div>
                <div className="text-[10px] opacity-70">
                  {seq.sequence.length.toLocaleString()} bp · {seq.topology} · {seq.features.length} features
                </div>
              </div>
              <button
                className="ml-1 hidden rounded px-1 text-xs text-red-400 group-hover:block hover:bg-red-400/10"
                onClick={(e) => {
                  e.stopPropagation();
                  onRemove(seq.id);
                }}
                title="Remove"
              >
                ×
              </button>
            </div>
          ))
        )}
      </div>
    </aside>
  );
}