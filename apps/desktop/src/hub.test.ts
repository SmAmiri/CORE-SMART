import { describe, expect, it } from "vitest";
import type { HubView } from "./generated/HubView";
import { bindingCounts, shortHash } from "./hub";

const view: HubView = {
  name: "Synthetic Project",
  lang: "fa",
  has_manifest: true,
  bindings: [
    {
      id: "decisions",
      kind: "table",
      relative: "control/decisions.md",
      present: true,
      entries: 0,
      diagnostics: [],
    },
    {
      id: "absent",
      kind: "file",
      relative: "control/absent.md",
      present: false,
      entries: 0,
      diagnostics: [],
    },
  ],
  diagnostics: ["unchecked top-level key: future_key"],
};

describe("hub view model", () => {
  it("counts present and missing bindings", () => {
    expect(bindingCounts(view)).toEqual({ present: 1, missing: 1 });
  });

  it("shows only a short hash for a recent workspace", () => {
    expect(shortHash("0123456789abcdef")).toBe("01234567");
  });
});
