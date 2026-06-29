import type { HistoryEvent } from "../types";

interface Props {
  events: HistoryEvent[];
}

export function HistoryPanel({ events }: Props) {
  const sorted = [...events].reverse();

  return (
    <div className="rounded-lg border border-[var(--border)] bg-[var(--bg-secondary)] p-4">
      <h3 className="mb-3 text-sm font-semibold">Edit History</h3>
      {sorted.length === 0 ? (
        <p className="text-sm text-[var(--text-secondary)]">No history events yet.</p>
      ) : (
        <div className="space-y-2 max-h-96 overflow-y-auto">
          {sorted.map((event) => (
            <div
              key={event.id}
              className="rounded border border-[var(--border)] bg-[var(--bg-tertiary)] px-3 py-2 text-sm"
            >
              <div className="font-medium">{event.description}</div>
              <div className="text-xs text-[var(--text-secondary)] mt-1">
                {event.command} · {new Date(event.timestamp).toLocaleString()}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}