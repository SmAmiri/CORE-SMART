import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import { bindingsForPacks, buildWizardManifest, listWizardPacks } from "./wizard";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const packs = [
  {
    id: "smart-control",
    version: "0.1.0",
    name_key: "pack-smart-control-name",
    source: "builtin",
    entities: [
      { id: "decision", kind: "table", required: true },
      { id: "report", kind: "folder", required: false },
    ],
    warnings: [],
  },
];

describe("wizard IPC", () => {
  it("lists built-in and user packs", async () => {
    vi.mocked(invoke).mockResolvedValue(packs);
    await expect(listWizardPacks()).resolves.toEqual(packs);
    expect(invoke).toHaveBeenCalledWith("list_wizard_packs");
  });

  it("builds and validates a draft through the typed command", async () => {
    const draft = { text: "schema = ...", diagnostics: [] };
    vi.mocked(invoke).mockResolvedValue(draft);
    await expect(buildWizardManifest("Atlas", "fa", ["smart-control"], [])).resolves.toEqual(draft);
    expect(invoke).toHaveBeenCalledWith("build_wizard_manifest", {
      name: "Atlas",
      lang: "fa",
      packs: ["smart-control"],
      bindings: [],
    });
  });

  it("derives one binding per selected entity", () => {
    const rows = bindingsForPacks(packs, ["smart-control"]);
    expect(rows).toHaveLength(2);
    expect(rows[1]).toEqual({
      id: "report",
      kind: "folder",
      path: "",
      label: "",
      glob: "*.md",
    });
  });
});
