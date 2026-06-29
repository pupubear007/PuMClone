import type { DigestResult, RestrictionEnzyme, RestrictionSite } from "../types";

interface Props {
  enzymes: RestrictionEnzyme[];
  selected: string[];
  sites: RestrictionSite[];
  digestResult: DigestResult | null;
  onToggle: (name: string) => void;
  onDigest: (name: string) => void;
}

export function EnzymePanel({
  enzymes,
  selected,
  sites,
  digestResult,
  onToggle,
  onDigest,
}: Props) {
  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <div className="rounded-lg border border-[var(--border)] bg-[var(--bg-secondary)] p-4">
        <h3 className="mb-3 text-sm font-semibold">Enzyme Set</h3>
        <div className="max-h-64 overflow-y-auto space-y-1">
          {enzymes.map((enzyme) => (
            <label
              key={enzyme.name}
              className="flex items-center gap-2 rounded px-2 py-1.5 text-sm hover:bg-[var(--bg-tertiary)] cursor-pointer"
            >
              <input
                type="checkbox"
                checked={selected.includes(enzyme.name)}
                onChange={() => onToggle(enzyme.name)}
                className="accent-[var(--accent)]"
              />
              <span className="font-medium w-16">{enzyme.name}</span>
              <span className="font-mono text-xs text-[var(--text-secondary)]">{enzyme.site}</span>
              <button
                className="ml-auto text-xs text-[var(--accent)] hover:underline"
                onClick={(e) => {
                  e.preventDefault();
                  onDigest(enzyme.name);
                }}
              >
                Digest
              </button>
            </label>
          ))}
        </div>
      </div>

      <div className="space-y-4">
        <div className="rounded-lg border border-[var(--border)] bg-[var(--bg-secondary)] p-4">
          <h3 className="mb-3 text-sm font-semibold">
            Cut Sites ({sites.length})
          </h3>
          <div className="max-h-48 overflow-y-auto">
            {sites.length === 0 ? (
              <p className="text-sm text-[var(--text-secondary)]">No sites found for selected enzymes.</p>
            ) : (
              <table className="w-full text-sm">
                <thead>
                  <tr className="text-xs text-[var(--text-secondary)]">
                    <th className="text-left py-1">Enzyme</th>
                    <th className="text-left py-1">Position</th>
                    <th className="text-left py-1">Site</th>
                  </tr>
                </thead>
                <tbody>
                  {sites.map((s, i) => (
                    <tr key={`${s.enzyme}-${s.position}-${i}`} className="border-t border-[var(--border)]">
                      <td className="py-1">{s.enzyme}</td>
                      <td className="py-1 font-mono">{s.position + 1}</td>
                      <td className="py-1 font-mono text-xs">{s.site}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        </div>

        {digestResult && (
          <div className="rounded-lg border border-[var(--border)] bg-[var(--bg-secondary)] p-4">
            <h3 className="mb-3 text-sm font-semibold">
              Digest: {digestResult.enzyme} ({digestResult.fragments.length} fragments)
            </h3>
            <div className="space-y-2">
              {digestResult.fragments.map((f, i) => (
                <div
                  key={i}
                  className="flex items-center gap-3 rounded bg-[var(--bg-tertiary)] px-3 py-2 text-sm"
                >
                  <span className="font-medium text-[var(--accent)]">#{i + 1}</span>
                  <span className="font-mono text-xs">
                    {f.start + 1}..{f.end}
                  </span>
                  <span className="text-[var(--text-secondary)]">{f.length} bp</span>
                  {f.overhang_length !== 0 && (
                    <span className="text-[var(--text-secondary)] text-xs">
                      {f.overhang_length > 0 ? "+" : ""}{f.overhang_length} overhang
                    </span>
                  )}
                </div>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}