import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import type { BoardView } from "./generated/BoardView";
import type { OnboardDiagnostic } from "./generated/OnboardDiagnostic";
import type { OnboardReport } from "./generated/OnboardReport";
import type { StatusPreview } from "./generated/StatusPreview";
import type { TableCandidate } from "./generated/TableCandidate";
import {
  candidateKey,
  diagnosticKey,
  diagnosticLabelKey,
  reasonLabelKey,
  selectionFor,
  usableCandidates,
  getOnboardReport,
  getDistinctStatuses,
  getOnboardPreview,
} from "./onboard";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const candidate: TableCandidate = {
  relative: "notes.md",
  ordinal: 0,
  line: 3,
  hint_status: "Status",
  hint_title: "Task",
  hint_id: null,
  headers: ["Task", "Status"],
  rows: 2,
  bound: false,
  status_hint: "Status",
  usable: true,
  reasons: ["status-exact", "unbound"],
};

const report: OnboardReport = {
  has_manifest: false,
  candidates: [candidate],
  frontmatter: [],
  diagnostics: [{ code: "missing-binding", relative: "", line: 0, detail: "manifest-absent" }],
  scanned_files: 1,
  truncated: false,
};

describe("onboarding view model", () => {
  it("identifies a table by relative path and line", () => {
    expect(candidateKey(candidate)).toBe("notes.md:3");
  });

  it("deduplicates stable diagnostics", () => {
    const diagnostic: OnboardDiagnostic = {
      code: "missing-file",
      relative: "control/tasks.md",
      line: 0,
      detail: "declared-file-absent",
    };
    expect(diagnosticKey(diagnostic)).toBe(diagnosticKey({ ...diagnostic }));
  });

  it("maps known diagnostic and reason codes to locale keys", () => {
    expect(diagnosticLabelKey("ambiguous-header")).toBe("onboard-code-ambiguous-header");
    expect(diagnosticLabelKey("invented-code")).toBe("onboard-code-unknown");
    expect(reasonLabelKey("status-exact")).toBe("onboard-reason-status-exact");
  });

  it("keeps only candidates a human can map", () => {
    expect(usableCandidates(report)).toEqual([candidate]);
    expect(usableCandidates({ ...report, candidates: [{ ...candidate, usable: false }] })).toEqual([]);
  });

  it("builds a human selection without inventing a title column", () => {
    expect(selectionFor(candidate, "Status", "")).toEqual({
      relative: "notes.md",
      line: 3,
      status_header: "Status",
      title_header: null,
    });
  });
});

describe("typed onboarding IPC wrappers", () => {
  it("scans a workspace without writing", async () => {
    vi.mocked(invoke).mockResolvedValue(report);
    await expect(getOnboardReport("synthetic/path")).resolves.toEqual(report);
    expect(invoke).toHaveBeenCalledWith("onboard_scan", { path: "synthetic/path" });
  });

  it("counts distinct statuses before rendering", async () => {
    const preview: StatusPreview = { distinct: 3, rows: 12 };
    vi.mocked(invoke).mockResolvedValue(preview);
    const selection = selectionFor(candidate, "Status", "Task");
    await expect(getDistinctStatuses("synthetic/path", selection)).resolves.toEqual(preview);
    expect(invoke).toHaveBeenCalledWith("onboard_distinct", { path: "synthetic/path", selection });
  });

  it("reuses the board view command model for the temporary mapping", async () => {
    const view: BoardView = {
      has_manifest: true,
      binding: "onboard",
      kind: "table",
      state: "valid",
      columns: [],
      diagnostics: [],
      total: 0,
    };
    vi.mocked(invoke).mockResolvedValue(view);
    const selection = selectionFor(candidate, "Status", null);
    await expect(getOnboardPreview("synthetic/path", selection)).resolves.toEqual(view);
    expect(invoke).toHaveBeenCalledWith("onboard_preview", { path: "synthetic/path", selection });
  });
});
