import { invoke } from "@tauri-apps/api/core";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import type { HubView } from "./generated/HubView";
import type { RecentWorkspace } from "./generated/RecentWorkspace";

export async function pickDirectory(): Promise<string | null> {
  const selected = await openDialog({ directory: true, multiple: false });
  return typeof selected === "string" ? selected : null;
}

export function openWorkspace(path: string): Promise<HubView> {
  return invoke<HubView>("open_workspace", { path });
}

export function listRecentWorkspaces(): Promise<RecentWorkspace[]> {
  return invoke<RecentWorkspace[]>("list_recent_workspaces");
}
