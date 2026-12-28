import { invoke } from "@tauri-apps/api/core";
import type { OpenedProject } from "./generated/OpenedProject";
import type { ProjectSummary } from "./generated/ProjectSummary";
import type { ProjectStart } from "./generated/ProjectStart";
import type { StartRequest } from "./generated/StartRequest";
import type { IdeationView } from "./generated/IdeationView";
import type { InspectExistingProject } from "./generated/InspectExistingProject";

export function listProjects(): Promise<ProjectSummary[]> {
  return invoke<ProjectSummary[]>("list_projects");
}

export function addExistingProject(
  path: string,
  remember: boolean,
  name?: string | null
): Promise<OpenedProject> {
  const args: Record<string, unknown> = { path, remember };
  if (name !== undefined && name !== null) args.name = name;
  return invoke<OpenedProject>("add_existing_project", args);
}

/** Read-only inspection of a folder chosen on the start page; writes nothing. */
export function inspectExistingProject(path: string): Promise<InspectExistingProject> {
  return invoke<InspectExistingProject>("inspect_existing_project", { path });
}

export function openSavedProject(id: string): Promise<OpenedProject> {
  return invoke<OpenedProject>("open_saved_project", { id });
}

export function reconnectProject(
  id: string,
  path: string,
  remember: boolean
): Promise<OpenedProject> {
  return invoke<OpenedProject>("reconnect_project", { id, path, remember });
}

/** Forget the saved location; the entry and all project files stay. */
export function forgetProjectPath(id: string): Promise<ProjectSummary> {
  return invoke<ProjectSummary>("forget_project_path", { id });
}

/** Remove a project from CORE-SMART's list only; the folder and its files stay. */
export function removeProject(id: string): Promise<void> {
  return invoke<void>("remove_project", { id });
}

export function createProject(
  parent: string,
  name: string,
  lang: string,
  remember: boolean
): Promise<OpenedProject> {
  return invoke<OpenedProject>("create_project", { parent, name, lang, remember });
}

/** Create a project from the start screen (ADR-0030). */
export function startProject(
  parent: string,
  request: StartRequest,
  lang: string,
  remember: boolean
): Promise<OpenedProject> {
  return invoke<OpenedProject>("start_project", { parent, request, lang, remember });
}

/** Rename inside CORE-SMART only; the folder keeps its name. */
export function renameProject(id: string, name: string): Promise<ProjectSummary> {
  return invoke<ProjectSummary>("rename_project", { id, name });
}

/** Complete or change the start answers later. */
export function updateProjectStart(id: string, start: ProjectStart): Promise<ProjectSummary> {
  return invoke<ProjectSummary>("update_project_start", { id, start });
}

/** Which ideation folders the open project has (ADR-0031); reads only. */
export function ideationStatus(root: string): Promise<IdeationView> {
  return invoke<IdeationView>("ideation_status", { root });
}

/** Create the missing ideation folders; existing files are never changed. */
export function ensureIdeation(root: string): Promise<IdeationView> {
  return invoke<IdeationView>("ensure_ideation", { root });
}

/** True when every ideation folder exists as a plain folder. */
export function ideationComplete(view: IdeationView): boolean {
  return view.missing.length === 0 && view.blocked.length === 0;
}

/** Error codes the backend returns (projects.rs `ProjectError::code`). */
export const PROJECT_ERROR_CODES = [
  "project-not-found",
  "project-path-not-saved",
  "project-folder-missing",
  "project-not-a-directory",
  "project-already-registered",
  "project-invalid-name",
  "project-parent-missing",
  "project-folder-exists",
  "project-create-failed",
  "project-profile-failed",
  "project-registry-corrupt",
  "project-registry-write",
  "project-open-failed",
  "project-copy-failed",
  "project-manifest-corrupt",
  "project-manifest-unsupported",
  "project-file-exists",
  "project-folder-unreadable",
  "project-folder-not-writable",
] as const;

export type ProjectErrorCode = (typeof PROJECT_ERROR_CODES)[number];

export function projectErrorCode(error: unknown): ProjectErrorCode {
  return typeof error === "string" && (PROJECT_ERROR_CODES as readonly string[]).includes(error)
    ? (error as ProjectErrorCode)
    : "project-open-failed";
}

/** The localized message id for a backend error. */
export function projectErrorKey(error: unknown): string {
  return `error-${projectErrorCode(error)}`;
}

/** Errors the user resolves by choosing the project's folder again. */
export function needsFolder(code: ProjectErrorCode): boolean {
  return (
    code === "project-path-not-saved" ||
    code === "project-folder-missing" ||
    code === "project-not-a-directory"
  );
}

/**
 * Guards against late responses: every project switch takes a new ticket, and
 * a result is applied only while its ticket is still the current one.
 */
export function createSessionGate(): {
  next: () => number;
  isCurrent: (ticket: number) => boolean;
} {
  let current = 0;
  return {
    next: () => ++current,
    isCurrent: (ticket) => ticket === current,
  };
}
