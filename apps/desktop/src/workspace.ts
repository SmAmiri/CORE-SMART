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

export type ListedLocation =
  | { state: "ready"; path: string }
  | { state: "not-remembered" }
  | { state: "missing" };

/** Where a listed project is: its remembered folder, or why it cannot open. */
export function locateProject(hash: string): Promise<ListedLocation> {
  return invoke<ListedLocation>("locate_project", { hash });
}

/** Remember the open project's folder in application data (explicit action). */
export function rememberProject(path: string): Promise<void> {
  return invoke<void>("remember_project", { path });
}

/** Forget a remembered folder; the project stays listed and untouched. */
export function forgetProject(hash: string): Promise<void> {
  return invoke<void>("forget_project", { hash });
}

/** Re-link a listed project whose folder is gone to a folder picked now. */
export function relinkProject(hash: string, path: string): Promise<string> {
  return invoke<string>("relink_project", { hash, path });
}

/** Create a new project: one empty folder plus its profile in application data. */
export function createProject(parent: string, name: string, lang: string, remember: boolean): Promise<string> {
  return invoke<string>("create_project", { parent, name, lang, remember });
}

/** Failure codes the shell shows as sentences; anything else is "failed". */
export const PROJECT_ERRORS = [
  "exists",
  "bad-name",
  "parent-missing",
  "create-failed",
  "profile-failed",
  "folder-missing",
  "not-listed",
  "not-missing",
  "already-listed",
  "data-io",
] as const;
export type ProjectErrorCode = (typeof PROJECT_ERRORS)[number] | "failed";

export function projectErrorCode(error: unknown): ProjectErrorCode {
  const text = typeof error === "string" ? error : error instanceof Error ? error.message : "";
  return (PROJECT_ERRORS as readonly string[]).includes(text) ? (text as ProjectErrorCode) : "failed";
}
