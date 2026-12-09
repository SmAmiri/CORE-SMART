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

/** Path hash of a folder, the identity the recent list keeps (ADR-0016). */
export function workspaceHash(path: string): Promise<string> {
  return invoke<string>("workspace_hash", { path });
}

/**
 * A listed project is re-opened only when the folder picked again has the
 * listed hash: the list never stores a path, so the match is the check.
 */
export function matchesListed(listedHash: string, pickedHash: string): boolean {
  return listedHash.length > 0 && listedHash === pickedHash;
}

/** Local calendar date of a recent entry, `YYYY-MM-DD`. */
export function openedDate(openedAt: bigint | number): string {
  const value = new Date(Number(openedAt));
  const pad = (part: number) => String(part).padStart(2, "0");
  return `${value.getFullYear()}-${pad(value.getMonth() + 1)}-${pad(value.getDate())}`;
}
