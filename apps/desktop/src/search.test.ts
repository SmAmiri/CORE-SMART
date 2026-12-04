import { describe, expect, it } from "vitest";
import type { SearchView } from "./generated/SearchView";
import {
  escapeSnippet,
  kindKey,
  moveActive,
  phaseFor,
  relativeLabel,
  stateKey,
} from "./search";

function view(hits: unknown[] = [], state = "ready"): SearchView {
  return {
    state,
    query: "authentication",
    hits: hits as SearchView["hits"],
    scanned: 3,
    indexed: 3,
    skipped: 0,
    errors: 0,
    fuzzy_count: 0,
  };
}

describe("search phases", () => {
  it("distinguishes loading, empty, no-result, results and error", () => {
    expect(phaseFor(null, true, false, "auth")).toBe("loading");
    expect(phaseFor(null, false, true, "auth")).toBe("error");
    expect(phaseFor(null, false, false, "")).toBe("empty");
    expect(phaseFor(view([]), false, false, "auth")).toBe("no-results");
    expect(
      phaseFor(
        view([
          {
            location: { relative_path: "docs/a.md", line: 2, line_end: 2, section: "Decision" },
            file_name: "a.md",
            title: "A",
            snippet: "text",
            kind: "text",
            task_open: false,
            fuzzy: false,
          },
        ]),
        false,
        false,
        "auth",
      ),
    ).toBe("results");
  });
});

describe("keyboard navigation", () => {
  it("moves the active result with arrows and keeps it in range", () => {
    expect(moveActive(-1, "ArrowDown", 3)).toBe(0);
    expect(moveActive(0, "ArrowDown", 3)).toBe(1);
    expect(moveActive(0, "ArrowUp", 3)).toBe(2);
    expect(moveActive(2, "ArrowDown", 3)).toBe(0);
    expect(moveActive(1, "Enter", 3)).toBe(1);
  });
});

describe("safe display", () => {
  it("shows only the relative project path", () => {
    const relative = "docs/review-file.md";
    expect(relativeLabel(relative, "/absolute/workspace/root")).toBe(relative);
    expect(relativeLabel(relative, "/absolute/workspace/root")).not.toContain("/absolute");
  });

  it("escapes snippet markup", () => {
    const escaped = escapeSnippet("<script>alert(1)</script> & more");
    expect(escaped).not.toContain("<script>");
    expect(escaped).toContain("&lt;");
    expect(escaped).toContain("&amp;");
  });
});

describe("localised keys", () => {
  it("maps states and result kinds to stable Fluent ids", () => {
    expect(stateKey("stale")).toBe("search-state-stale");
    expect(kindKey("task")).toBe("search-kind-task");
    expect(kindKey("text")).toBe("search-kind-text");
  });
});
