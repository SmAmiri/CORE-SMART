import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import type { CockpitView } from "./generated/CockpitView";
import { anomalyKey, cockpitCounts, freshnessKey, getCockpit, slotKey } from "./cockpit";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const view: CockpitView = {
  has_manifest: true,
  slots: [
    {
      id: "current-plan",
      kind: "field",
      relative: "control/current-plan.md",
      present: true,
      entries: 1,
      date: "2026-12-01",
      freshness: "fresh",
      anomalies: [],
    },
    {
      id: "problems",
      kind: "file",
      relative: "control/problems.md",
      present: true,
      entries: 0,
      date: null,
      freshness: "stale",
      anomalies: ["empty-slot"],
    },
    {
      id: "obstacles",
      kind: "file",
      relative: "control/absent.md",
      present: false,
      entries: 0,
      date: null,
      freshness: "unknown",
      anomalies: ["missing-file"],
    },
  ],
  anomalies: ["empty-slot", "missing-file"],
};

describe("cockpit view model", () => {
  it("counts fresh, stale and unknown slots", () => {
    expect(cockpitCounts(view)).toEqual({ fresh: 1, stale: 1, unknown: 1 });
  });

  it("maps stable ids and codes to Fluent key suffixes", () => {
    expect(slotKey("current-plan")).toBe("cockpit-slot-current-plan");
    expect(freshnessKey("fresh")).toBe("freshness-fresh");
    expect(anomalyKey("missing-file")).toBe("anomaly-missing-file");
  });
});

describe("typed cockpit IPC wrapper", () => {
  it("calls the cockpit_view command with the workspace path", async () => {
    vi.mocked(invoke).mockResolvedValue(view);
    await expect(getCockpit("synthetic/path")).resolves.toEqual(view);
    expect(invoke).toHaveBeenCalledWith("cockpit_view", { path: "synthetic/path" });
  });
});
