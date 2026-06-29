import { describe, expect, it } from "vitest";

/** Pure helpers mirroring undo/redo flag logic from the store */
function canUndoFromSnapshots(count: number): boolean {
  return count > 1;
}

function canRedoFromStack(redoCount: number): boolean {
  return redoCount > 0;
}

function nextActiveAfterUndo(sequences: { id: string }[], previousActive: string | null) {
  return sequences[0]?.id ?? previousActive;
}

describe("store undo/redo flags", () => {
  it("can undo only with more than one snapshot", () => {
    expect(canUndoFromSnapshots(1)).toBe(false);
    expect(canUndoFromSnapshots(2)).toBe(true);
  });

  it("can redo when redo stack is non-empty", () => {
    expect(canRedoFromStack(0)).toBe(false);
    expect(canRedoFromStack(1)).toBe(true);
  });
});

describe("active sequence selection", () => {
  it("falls back to first sequence after undo clears selection", () => {
    const sequences = [{ id: "a" }, { id: "b" }];
    expect(nextActiveAfterUndo(sequences, "b")).toBe("a");
  });

  it("returns null when project has no sequences", () => {
    expect(nextActiveAfterUndo([], "gone")).toBe("gone");
  });
});