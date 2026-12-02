import { describe, expect, it } from "vitest";
import { diffLines } from "./diff";

describe("diff preview", () => {
  it("keeps identical lines as context", () => {
    expect(diffLines("one\ntwo", "one\ntwo")).toEqual([
      { kind: "context", text: "one" },
      { kind: "context", text: "two" },
    ]);
  });

  it("shows the replaced value as removed then added", () => {
    expect(diffLines("Status: old", "Status: new")).toEqual([
      { kind: "removed", text: "Status: old" },
      { kind: "added", text: "Status: new" },
    ]);
  });

  it("shows an appended table row as added", () => {
    const lines = diffLines("| old |", "| old |\n| new |");
    expect(lines).toContainEqual({ kind: "added", text: "| new |" });
    expect(lines.filter((line) => line.kind === "removed")).toEqual([]);
  });
});
