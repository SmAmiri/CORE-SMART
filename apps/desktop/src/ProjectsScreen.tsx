import { useState, type ReactNode } from "react";
import type { ProjectSummary } from "./generated/ProjectSummary";
import type { ProjectStart } from "./generated/ProjectStart";
import type { StartPath } from "./generated/StartPath";
import type { NameStatus } from "./generated/NameStatus";
import type { DocumentsStatus } from "./generated/DocumentsStatus";
import type { StartRequest } from "./generated/StartRequest";
import { textDirection, translate, type Locale } from "./i18n";
import { AutoValue, BidiText, PathValue } from "./bidi";
import { formatCount } from "./status";

export type ProjectRowError = { id: string; key: string; reselect: boolean };

/** The four ways in (ADR-0030); kept for compatibility, see ADR-0035. */
export const START_PATHS: StartPath[] = ["defined-idea", "partial-idea", "no-idea", "existing"];
export const NAME_STATUSES: NameStatus[] = ["definite", "temporary", "none"];
export const DOCUMENTS_STATUSES: DocumentsStatus[] = [
  "from-scratch",
  "outline",
  "files",
  "partly-built",
];

/** The name answer a start path suggests; the user can change it. */
export function defaultNameStatus(path: StartPath): NameStatus {
  if (path === "defined-idea") return "definite";
  if (path === "partial-idea") return "temporary";
  return "none";
}

/** Only an idea the user already has asks what material exists. */
export function asksDocuments(path: StartPath): boolean {
  return path === "defined-idea" || path === "partial-idea";
}

/** Material that usually already lives in a folder: offer to bring it in. */
export function suggestsExistingFolder(documents: DocumentsStatus): boolean {
  return documents === "files" || documents === "partly-built";
}

/** Build the request the backend validates; empty names become "no name yet". */
export function buildStartRequest(
  path: StartPath,
  nameStatus: NameStatus,
  name: string,
  documents: DocumentsStatus
): StartRequest {
  const trimmed = name.trim();
  const status: NameStatus = nameStatus !== "none" && trimmed === "" ? "none" : nameStatus;
  const start: ProjectStart = { path, name_status: status };
  if (asksDocuments(path)) start.documents = documents;
  return { name: status === "none" ? "" : trimmed, start };
}

/**
 * Relative-open-time bucket, mirroring `coresmart-core::relative_time`
 * (ADR-0035 decision 4): the kernel owns the arithmetic, the shell only
 * formats. Keep the thresholds in step with the core.
 */
export type RelativeBucket =
  | { kind: "today" }
  | { kind: "yesterday" }
  | { kind: "days" | "weeks" | "months"; count: number };

export function relativeBucket(thenMs: number, nowMs: number): RelativeBucket {
  const DAY = 86_400_000;
  const days = Math.max(0, Math.floor((nowMs - thenMs) / DAY));
  if (days === 0) return { kind: "today" };
  if (days === 1) return { kind: "yesterday" };
  if (days < 7) return { kind: "days", count: days };
  if (days < 30) return { kind: "weeks", count: Math.floor(days / 7) };
  return { kind: "months", count: Math.floor(days / 30) };
}

export function formatRelative(locale: Locale, thenMs: number, nowMs: number): string {
  const bucket = relativeBucket(thenMs, nowMs);
  if (bucket.kind === "today") return translate(locale, "startpage-today");
  if (bucket.kind === "yesterday") return translate(locale, "startpage-yesterday");
  return translate(locale, `startpage-${bucket.kind}`, {
    count: formatCount(locale, bucket.count),
  });
}

/** A small, quiet sapling: two leaves on a stem. Decorative only. */
export function Sapling({ size = 56 }: { size?: number }) {
  return (
    <svg
      className="sapling"
      width={size}
      height={size}
      viewBox="0 0 64 64"
      aria-hidden="true"
      focusable="false"
    >
      <path d="M32 58 V30" stroke="currentColor" strokeWidth="3" strokeLinecap="round" fill="none" />
      <path d="M32 34 C20 34 14 26 14 16 C26 16 32 24 32 34 Z" fill="currentColor" opacity="0.55" />
      <path d="M32 28 C42 28 50 22 50 10 C38 10 32 18 32 28 Z" fill="currentColor" opacity="0.85" />
      <path d="M22 58 H42" stroke="currentColor" strokeWidth="3" strokeLinecap="round" opacity="0.4" />
    </svg>
  );
}

/** The start page's core with three buds (mockup). Decorative only. */
export function StartPageCore() {
  return (
    <svg className="start-core" viewBox="0 0 300 300" aria-hidden="true" focusable="false">
      <path d="M150 58 C150 20 190 14 214 30" fill="none" className="core-line" strokeWidth="3" strokeLinecap="round" />
      <path d="M242 160 C275 150 288 118 280 96" fill="none" className="core-line" strokeWidth="3" strokeLinecap="round" />
      <path d="M70 232 C40 255 18 238 14 214" fill="none" className="core-line" strokeWidth="3" strokeLinecap="round" />
      <circle cx="214" cy="30" r="9" className="core-bud" strokeWidth="3" />
      <circle cx="280" cy="96" r="9" className="core-bud" strokeWidth="3" />
      <circle cx="14" cy="214" r="9" className="core-bud" strokeWidth="3" />
      <circle cx="150" cy="150" r="96" className="core-disc" />
      <circle cx="150" cy="150" r="96" fill="none" className="core-ring" strokeWidth="3" strokeDasharray="2 9" strokeLinecap="round" transform="scale(1.1) translate(-15 -15)" />
      <text x="150" y="158" textAnchor="middle" fontSize="22" fontWeight="700" className="core-word">CORE</text>
    </svg>
  );
}

export type StartStep = { kind: "choose" } | { kind: "new"; path: StartPath } | { kind: "existing" };

/**
 * Start page (mockup, ADR-0035): core column with one "new project"
 * button; panel with the project list, an empty state, the simple
 * new-project form, or a folder-missing error above the list.
 * `initialStep`/`initialDocuments` stay for tests/compatibility.
 */
export function ProjectsScreen({
  locale,
  projects,
  busy,
  rowError,
  error,
  notice,
  onAddExisting,
  onOpen,
  onReselect,
  onForget,
  onRemove,
  onRename,
  onPickLocation,
  onStart,
  onCreate,
  initialStep = { kind: "choose" },
  initialDocuments = "from-scratch",
}: {
  locale: Locale;
  projects: ProjectSummary[];
  busy: boolean;
  rowError: ProjectRowError | null;
  error: string | null;
  notice: string | null;
  onAddExisting: (remember: boolean) => void;
  onOpen: (project: ProjectSummary, remember: boolean) => void;
  onReselect: (project: ProjectSummary, remember: boolean) => void;
  onForget: (project: ProjectSummary) => void;
  onRemove: (project: ProjectSummary) => void;
  onRename: (project: ProjectSummary, name: string) => void;
  onPickLocation: () => Promise<string | null>;
  onStart: (request: StartRequest, parent: string, remember: boolean) => void;
  /** Simple-form create (name + parent folder); falls back to onStart. */
  onCreate?: (name: string, parent: string) => void;
  /** Where the screen opens; tests only. */
  initialStep?: StartStep;
  initialDocuments?: DocumentsStatus;
}) {
  const [view, setView] = useState<"list" | "create" | "existing">(
    initialStep.kind === "new" ? "create" : initialStep.kind === "existing" ? "existing" : "list"
  );
  const [remember, setRemember] = useState(false);
  const t = (id: string, args?: Record<string, string>) => translate(locale, id, args);
  const now = Date.now();

  const messages = (
    <>
      {error ? <p role="alert">{t(error)}</p> : null}
      {notice ? <p role="status">{notice}</p> : null}
      {busy ? <p role="status">{t("projects-working")}</p> : null}
    </>
  );

  const missing = projects.filter((project) => project.folder_missing);

  return (
    <section className="startpage" dir={textDirection(locale)}>
      <div className="startpage-hero">
        <div className="startpage-core-wrap" aria-hidden="true">
          <StartPageCore />
        </div>
        <h2 className="startpage-title">{t("startpage-hero-title")}</h2>
        <p className="startpage-lead">{t("startpage-hero-lead")}</p>
        {view === "list" ? messages : null}
        <div className="startpage-actions">
          <button
            type="button"
            className="startpage-btn primary"
            disabled={busy}
            onClick={() => setView("create")}
          >
            {t("startpage-new")}
          </button>
          {/* ADR-0030's existing-folder path, kept disabled as-is (ADR-0035d). */}
          <button type="button" className="startpage-btn" disabled data-start="existing">
            {t("start-path-existing")}
          </button>
        </div>
      </div>

      <div className="startpage-panel">
        {view === "create" ? (
          <SimpleNewProjectForm
            locale={locale}
            path={initialStep.kind === "new" ? initialStep.path : "defined-idea"}
            initialDocuments={initialDocuments}
            busy={busy}
            messages={messages}
            onPickLocation={onPickLocation}
            onCancel={() => setView("list")}
            onSubmit={(name, parent) => {
              if (onCreate) onCreate(name, parent);
              else
                onStart(
                  buildStartRequest("defined-idea", "definite", name, "from-scratch"),
                  parent,
                  true
                );
            }}
          />
        ) : view === "existing" ? (
          <div className="startpage-existing">
            <h3>{t("start-path-existing")}</h3>
            {messages}
            <p>{t("start-existing-help")}</p>
            <label>
              <input
                type="checkbox"
                checked={remember}
                onChange={(event) => setRemember(event.target.checked)}
              />{" "}
              {t("projects-remember")}
            </label>
            <p className="start-hint">{t("projects-remember-help")}</p>
            <button
              type="button"
              className="startpage-btn"
              disabled={busy}
              onClick={() => onAddExisting(remember)}
            >
              {t("projects-add-existing")}
            </button>
          </div>
        ) : projects.length === 0 ? (
          <div className="startpage-empty">
            <b>{t("startpage-empty-title")}</b>
            <p>{t("startpage-empty-lead")}</p>
          </div>
        ) : (
          <div>
            <h3 className="startpage-panel-title">{t("startpage-list-title")}</h3>
            {missing.map((project) => (
              <div key={project.id} className="startpage-err" role="alert">
                <BidiText
                  locale={locale}
                  id="startpage-folder-missing"
                  args={{ name: project.name }}
                />
                <br />
                <button
                  type="button"
                  className="startpage-btn small"
                  disabled={busy}
                  onClick={() => onRemove(project)}
                >
                  {t("startpage-remove")}
                </button>
              </div>
            ))}
            <ul className="startpage-list">
              {projects.map((project) => (
                <ProjectRow
                  key={project.id}
                  locale={locale}
                  project={project}
                  busy={busy}
                  rowError={rowError}
                  now={now}
                  onOpen={() => onOpen(project, true)}
                  onReselect={() => onReselect(project, remember)}
                  onForget={() => onForget(project)}
                  onRemove={() => onRemove(project)}
                  onRename={(name) => onRename(project, name)}
                />
              ))}
            </ul>
            <p className="startpage-note">{t("startpage-remove-note")}</p>
          </div>
        )}
      </div>
    </section>
  );
}

function ProjectRow({
  locale,
  project,
  busy,
  rowError,
  now,
  onOpen,
  onReselect,
  onForget,
  onRemove,
  onRename,
}: {
  locale: Locale;
  project: ProjectSummary;
  busy: boolean;
  rowError: ProjectRowError | null;
  now: number;
  onOpen: () => void;
  onReselect: () => void;
  onForget: () => void;
  onRemove: () => void;
  onRename: (name: string) => void;
}) {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(project.name);
  const t = (id: string) => translate(locale, id);
  return (
    <li data-project={project.id}>
      <div
        className="startpage-proj"
        role="button"
        tabIndex={busy ? -1 : 0}
        aria-disabled={busy}
        onClick={() => !busy && !editing && onOpen()}
        onKeyDown={(event) => {
          if (!busy && !editing && (event.key === "Enter" || event.key === " ")) {
            event.preventDefault();
            onOpen();
          }
        }}
      >
        <span className="startpage-bud" aria-hidden="true" />
        <span className="startpage-proj-text">
          {editing ? (
            <span className="project-rename">
              <input
                type="text"
                name="project-display-name"
                value={draft}
                aria-label={t("projects-rename-label")}
                onClick={(event) => event.stopPropagation()}
                onChange={(event) => setDraft(event.target.value)}
              />
              <button
                type="button"
                className="startpage-btn tiny"
                disabled={busy || draft.trim() === ""}
                onClick={(event) => {
                  event.stopPropagation();
                  onRename(draft);
                  setEditing(false);
                }}
              >
                {t("projects-rename-save")}
              </button>
              <button
                type="button"
                className="startpage-btn tiny"
                onClick={(event) => {
                  event.stopPropagation();
                  setEditing(false);
                }}
              >
                {t("projects-rename-cancel")}
              </button>
            </span>
          ) : (
            <b>
              <AutoValue>{project.name}</AutoValue>
            </b>
          )}
          {project.path ? (
            <small className="startpage-path">
              <PathValue>{project.path}</PathValue>
            </small>
          ) : (
            <small className="startpage-path-state">
              {t(project.path_saved ? "projects-path-saved" : "projects-path-not-saved")}
            </small>
          )}
          {!editing ? (
            <span className="startpage-row-actions" onClick={(event) => event.stopPropagation()}>
              <button
                type="button"
                className="startpage-mini"
                disabled={busy}
                onClick={() => {
                  setDraft(project.name);
                  setEditing(true);
                }}
              >
                {t("projects-rename")}
              </button>
              {project.origin === "existing" && project.path_saved ? (
                <button type="button" className="startpage-mini" disabled={busy} onClick={onForget}>
                  {t("projects-forget")}
                </button>
              ) : null}
            </span>
          ) : null}
        </span>
        <span className="startpage-when">{formatRelative(locale, project.last_opened_at, now)}</span>
        <button
          type="button"
          className="startpage-x"
          data-remove={project.id}
          aria-label={t("projects-remove")}
          disabled={busy}
          onClick={(event) => {
            event.stopPropagation();
            onRemove();
          }}
        >
          ×
        </button>
      </div>
      {rowError && rowError.id === project.id ? (
        <p role="alert" className="startpage-row-error">
          {t(rowError.key)}{" "}
          {rowError.reselect ? (
            <button type="button" className="startpage-btn tiny" disabled={busy} onClick={onReselect}>
              {t("projects-choose-again")}
            </button>
          ) : null}
        </p>
      ) : null}
    </li>
  );
}

/** The simple form's create button needs a parent folder and a non-empty name. */
export function createButtonDisabled(
  name: string,
  parent: string | null,
  busy: boolean
): boolean {
  return busy || !parent || !name.trim();
}

function SimpleNewProjectForm({
  locale,
  path,
  initialDocuments,
  busy,
  messages,
  onPickLocation,
  onCancel,
  onSubmit,
}: {
  locale: Locale;
  path: StartPath;
  initialDocuments: DocumentsStatus;
  busy: boolean;
  messages: ReactNode;
  onPickLocation: () => Promise<string | null>;
  onCancel: () => void;
  onSubmit: (name: string, parent: string) => void;
}) {
  const t = (id: string) => translate(locale, id);
  const [name, setName] = useState("");
  const [parent, setParent] = useState<string | null>(null);
  void path;
  void initialDocuments;
  // Name status/documents stay available for compatibility (ADR-0035).
  void defaultNameStatus;
  void asksDocuments;
  void suggestsExistingFolder;
  void buildStartRequest;

  return (
    <form
      className="startpage-create"
      onSubmit={(event) => {
        event.preventDefault();
        if (parent && name.trim()) onSubmit(name.trim(), parent);
      }}
    >
      <h3 className="startpage-panel-title">{t("startpage-new")}</h3>
      {messages}
      <label className="startpage-field">
        {t("startpage-name-label")}
        <input
          type="text"
          name="project-name"
          value={name}
          placeholder={t("startpage-name-placeholder")}
          onChange={(event) => setName(event.target.value)}
        />
      </label>
      <label className="startpage-field">
        {t("startpage-folder-label")}
        <span className="startpage-row">
          <input
            type="text"
            value={parent ?? ""}
            aria-label={t("startpage-folder-path-label")}
            placeholder={t("projects-new-no-location")}
            readOnly
          />
          <button
            type="button"
            className="startpage-btn"
            disabled={busy}
            onClick={() => void onPickLocation().then((chosen) => chosen && setParent(chosen))}
          >
            {t("startpage-choose-folder")}
          </button>
        </span>
      </label>
      <div className="startpage-actions startpage-actions-start">
        <button
          type="submit"
          className="startpage-btn primary"
          disabled={createButtonDisabled(name, parent, busy)}
        >
          {t("startpage-create")}
        </button>
        <button type="button" className="startpage-btn" onClick={onCancel}>
          {t("startpage-cancel")}
        </button>
      </div>
      <p className="startpage-note">{t("startpage-no-progress-note")}</p>
    </form>
  );
}

/** The active project's name, always visible while a dashboard is open. */
export function ActiveProject({ locale, name }: { locale: Locale; name: string }) {
  return (
    <p className="active-project" role="status">
      <BidiText locale={locale} id="project-active" args={{ name }} />
    </p>
  );
}

/**
 * Start answers inside the project (ADR-0030), kept for compatibility
 * (ADR-0035 touches only the start screen).
 */
export function ProjectStartCard({
  locale,
  project,
  onRename,
  onUpdateStart,
}: {
  locale: Locale;
  project: ProjectSummary;
  onRename: (name: string) => void;
  onUpdateStart: (start: ProjectStart) => void;
}) {
  const start = project.start;
  const [name, setName] = useState(project.name);
  const [nameStatus, setNameStatus] = useState<NameStatus>(start?.name_status ?? "definite");
  const [documents, setDocuments] = useState<DocumentsStatus>(
    start?.documents ?? "from-scratch"
  );
  const t = (id: string) => translate(locale, id);
  if (!start) return null;
  const unsettled = start.name_status !== "definite";
  return (
    <details className="project-start" open={unsettled}>
      <summary>{t("start-card-title")}</summary>
      <p>
        {t(`start-path-${start.path}`)}
        {start.documents ? ` · ${t(`start-documents-${start.documents}`)}` : ""}
      </p>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (name.trim() !== "" && name.trim() !== project.name) onRename(name);
          const next: ProjectStart = { ...start, name_status: nameStatus };
          if (start.documents !== undefined || asksDocuments(start.path)) next.documents = documents;
          onUpdateStart(next);
        }}
      >
        <label>
          {t("projects-rename-label")}{" "}
          <input
            type="text"
            name="start-card-name"
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
        </label>{" "}
        <select
          name="start-card-name-status"
          value={nameStatus}
          aria-label={t("start-name-question")}
          onChange={(event) => setNameStatus(event.target.value as NameStatus)}
        >
          {NAME_STATUSES.map((status) => (
            <option key={status} value={status}>
              {t(`start-name-${status}`)}
            </option>
          ))}
        </select>{" "}
        <select
          name="start-card-documents"
          value={documents}
          aria-label={t("start-documents-question")}
          onChange={(event) => setDocuments(event.target.value as DocumentsStatus)}
        >
          {DOCUMENTS_STATUSES.map((status) => (
            <option key={status} value={status}>
              {t(`start-documents-${status}`)}
            </option>
          ))}
        </select>{" "}
        <button type="submit">{t("projects-rename-save")}</button>
      </form>
      <p className="start-hint">{t("start-card-help")}</p>
    </details>
  );
}



