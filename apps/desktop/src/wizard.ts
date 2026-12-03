import { invoke } from "@tauri-apps/api/core";
import type { BindingInput } from "./generated/BindingInput";
import type { ManifestDraft } from "./generated/ManifestDraft";
import type { PackChoice } from "./generated/PackChoice";

export function listWizardPacks(): Promise<PackChoice[]> {
  return invoke<PackChoice[]>("list_wizard_packs");
}

export function buildWizardManifest(
  name: string,
  lang: string,
  packs: string[],
  bindings: BindingInput[]
): Promise<ManifestDraft> {
  return invoke<ManifestDraft>("build_wizard_manifest", { name, lang, packs, bindings });
}

export function saveWizardManifest(root: string, text: string): Promise<void> {
  return invoke<void>("save_wizard_manifest", { root, text });
}

export function exportWizardManifest(root: string, text: string): Promise<void> {
  return invoke<void>("export_wizard_manifest", { root, text });
}

export function bindingsForPacks(packs: PackChoice[], selected: string[]): BindingInput[] {
  const rows = new Map<string, BindingInput>();
  for (const pack of packs.filter((item) => selected.includes(item.id))) {
    for (const entity of pack.entities) {
      if (rows.has(entity.id)) continue;
      rows.set(entity.id, {
        id: entity.id,
        kind: entity.kind,
        path: "",
        label: "",
        glob: entity.kind === "folder" ? "*.md" : "",
      });
    }
  }
  return [...rows.values()];
}
