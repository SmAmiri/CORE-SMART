import { useState, type ReactNode } from "react";
import type { ProjectSummary } from "./generated/ProjectSummary";
import type { ProjectStart } from "./generated/ProjectStart";
import type { StartPath } from "./generated/StartPath";
import type { NameStatus } from "./generated/NameStatus";
import type { DocumentsStatus } from "./generated/DocumentsStatus";
import type { StartRequest } from "./generated/StartRequest";
import type { IdeationView } from "./generated/IdeationView";
import { textDirection, translate, type Locale } from "./i18n";
import { AutoValue, BidiText, PathValue } from "./bidi";

export type ProjectRowError = { id: string; key: string; reselect: boolean };

/** The four ways in, in the order the start screen offers them (ADR-0030). */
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

export type StartStep = { kind: "choose" } | { kind: "new"; path: StartPath } | { kind: "existing" };

/** Start screen: one question, four ways in, and the projects already listed. */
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
  onRename,
  onPickLocation,
  onStart,
  initialStep = { kind: "choose" },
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
  onRename: (project: ProjectSummary, name: string) => void;
  onPickLocation: () => Promise<string | null>;
  onStart: (request: StartRequest, parent: string, remember: boolean) => void;
  /** Where the screen opens; the start question unless a test says otherwise. */
  initialStep?: StartStep;
}) {
  const [step, setStep] = useState<StartStep>(initialStep);
  const [remember, setRemember] = useState(false);
  const t = (id: string, args?: Record<string, string>) => translate(locale, id, args);

  const messages = (
    <>
      {error ? <p role="alert">{t(error)}</p> : null}
      {notice ? <p role="status">{notice}</p> : null}
      {busy ? <p role="status">{t("projects-working")}</p> : null}
    </>
  );

  const back = (
    <button type="button" className="start-back" onClick={() => setStep({ kind: "choose" })}>
      {t("start-back")}
    </button>
  );

  return (
    <section className="shell-status projects start" dir={textDirection(locale)}>
      {step.kind === "choose" ? (
        <div className="start-hero">
          <Sapling />
          <h2>{t("start-question")}</h2>
          <p className="start-lead">{t("start-lead")}</p>
          {messages}
          <div className="start-choices" role="list">
            {START_PATHS.map((path) => (
              <button
                key={path}
                type="button"
                role="listitem"
                className="start-choice"
                data-start={path}
                disabled={busy}
                onClick={() => setStep(path === "existing" ? { kind: "existing" } : { kind: "new", path })}
              >
                {t(`start-path-${path}`)}
              </button>
            ))}
          </div>
        </div>
      ) : null}

      {step.kind === "new" ? (
        <NewProjectForm
          key={step.path}
          locale={locale}
          path={step.path}
          busy={busy}
          messages={messages}
          back={back}
          onPickLocation={onPickLocation}
          onStart={onStart}
          onUseExisting={() => setStep({ kind: "existing" })}
        />
      ) : null}

      {step.kind === "existing" ? (
        <div className="projects-add">
          {back}
          <h2>{t("start-path-existing")}</h2>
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
          <button type="button" disabled={busy} onClick={() => onAddExisting(remember)}>
            {t("projects-add-existing")}
          </button>
        </div>
      ) : null}

      {step.kind !== "new" && projects.length > 0 ? (
        <div className="projects-registered">
          <h3>{t("projects-title")}</h3>
          <ul className="projects-list">
            {projects.map((project) => (
              <ProjectRow
                key={project.id}
                locale={locale}
                project={project}
                busy={busy}
                rowError={rowError}
                onOpen={() => onOpen(project, remember)}
                onReselect={() => onReselect(project, remember)}
                onForget={() => onForget(project)}
                onRename={(name) => onRename(project, name)}
              />
            ))}
          </ul>
        </div>
      ) : null}
    </section>
  );
}

function ProjectRow({
  locale,
  project,
  busy,
  rowError,
  onOpen,
  onReselect,
  onForget,
  onRename,
}: {
  locale: Locale;
  project: ProjectSummary;
  busy: boolean;
  rowError: ProjectRowError | null;
  onOpen: () => void;
  onReselect: () => void;
  onForget: () => void;
  onRename: (name: string) => void;
}) {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(project.name);
  const t = (id: string) => translate(locale, id);
  return (
    <li data-project={project.id}>
      {editing ? (
        <form
          className="project-rename"
          onSubmit={(event) => {
            event.preventDefault();
            onRename(draft);
            setEditing(false);
          }}
        >
          <input
            type="text"
            name="project-display-name"
            value={draft}
            aria-label={t("projects-rename-label")}
            onChange={(event) => setDraft(event.target.value)}
          />
          <button type="submit" disabled={busy || draft.trim() === ""}>
            {t("projects-rename-save")}
          </button>
          <button type="button" onClick={() => setEditing(false)}>
            {t("projects-rename-cancel")}
          </button>
        </form>
      ) : (
        <strong>
          <AutoValue>{project.name}</AutoValue>
        </strong>
      )}{" "}
      <span className="project-path-state">
        {t(project.path_saved ? "projects-path-saved" : "projects-path-not-saved")}
      </span>{" "}
      <button type="button" disabled={busy} onClick={onOpen}>
        {t("projects-open")}
      </button>
      {!editing ? (
        <button
          type="button"
          disabled={busy}
          onClick={() => {
            setDraft(project.name);
            setEditing(true);
          }}
        >
          {t("projects-rename")}
        </button>
      ) : null}
      {project.path_saved ? (
        <button type="button" disabled={busy} onClick={onForget}>
          {t("projects-forget")}
        </button>
      ) : null}
      {rowError && rowError.id === project.id ? (
        <p role="alert">
          {t(rowError.key)}{" "}
          {rowError.reselect ? (
            <button type="button" disabled={busy} onClick={onReselect}>
              {t("projects-choose-again")}
            </button>
          ) : null}
        </p>
      ) : null}
    </li>
  );
}

function NewProjectForm({
  locale,
  path,
  busy,
  messages,
  back,
  onPickLocation,
  onStart,
  onUseExisting,
}: {
  locale: Locale;
  path: StartPath;
  busy: boolean;
  messages: ReactNode;
  back: ReactNode;
  onPickLocation: () => Promise<string | null>;
  onStart: (request: StartRequest, parent: string, remember: boolean) => void;
  onUseExisting: () => void;
}) {
  const [nameStatus, setNameStatus] = useState<NameStatus>(defaultNameStatus(path));
  const [name, setName] = useState("");
  const [documents, setDocuments] = useState<DocumentsStatus>("from-scratch");
  const [parent, setParent] = useState<string | null>(null);
  const [remember, setRemember] = useState(false);
  const t = (id: string) => translate(locale, id);
  const request = buildStartRequest(path, nameStatus, name, documents);
  const folder =
    request.start.name_status === "definite" ? request.name : t("start-folder-default");

  return (
    <form
      className="projects-new"
      onSubmit={(event) => {
        event.preventDefault();
        if (parent) onStart(request, parent, remember);
      }}
    >
      {back}
      <h2>{t(`start-path-${path}`)}</h2>
      <p className="start-lead">{t("start-new-lead")}</p>
      {messages}

      <fieldset className="start-question">
        <legend>{t("start-name-question")}</legend>
        {NAME_STATUSES.map((status) => (
          <label key={status}>
            <input
              type="radio"
              name="name-status"
              value={status}
              checked={nameStatus === status}
              onChange={() => setNameStatus(status)}
            />{" "}
            {t(`start-name-${status}`)}
          </label>
        ))}
        {nameStatus !== "none" ? (
          <input
            type="text"
            name="project-name"
            value={name}
            aria-label={t("projects-new-name")}
            placeholder={t(nameStatus === "definite" ? "start-name-placeholder" : "start-name-temp-placeholder")}
            onChange={(event) => setName(event.target.value)}
          />
        ) : null}
      </fieldset>

      {asksDocuments(path) ? (
        <fieldset className="start-question">
          <legend>{t("start-documents-question")}</legend>
          {DOCUMENTS_STATUSES.map((status) => (
            <label key={status}>
              <input
                type="radio"
                name="documents"
                value={status}
                checked={documents === status}
                onChange={() => setDocuments(status)}
              />{" "}
              {t(`start-documents-${status}`)}
            </label>
          ))}
          {suggestsExistingFolder(documents) ? (
            <p className="start-hint">
              {t("start-documents-existing-hint")}{" "}
              <button type="button" onClick={onUseExisting}>
                {t("start-use-existing")}
              </button>
            </p>
          ) : null}
        </fieldset>
      ) : null}

      <fieldset className="start-question">
        <legend>{t("start-location-question")}</legend>
        <p>
          {parent ? <PathValue>{parent}</PathValue> : t("projects-new-no-location")}{" "}
          <button
            type="button"
            disabled={busy}
            onClick={() => void onPickLocation().then((chosen) => chosen && setParent(chosen))}
          >
            {t("projects-new-choose-location")}
          </button>
        </p>
        <p className="start-hint">
          <BidiText locale={locale} id="start-folder-preview" args={{ folder }} />
        </p>
        <label>
          <input
            type="checkbox"
            checked={remember}
            onChange={(event) => setRemember(event.target.checked)}
          />{" "}
          {t("projects-remember")}
        </label>
        <p className="start-hint">{t("projects-new-help")}</p>
      </fieldset>

      <button type="submit" className="start-create" disabled={busy || !parent}>
        {t("projects-new-create")}
      </button>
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
 * Start answers inside the project, to be completed at any time. Changing
 * them or the name touches CORE-SMART's own data only, never the folder.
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

/**
 * Offers the ideation folders (ADR-0031) in a project that lacks them. Shows
 * nothing once they all exist; creating them never changes existing files.
 */
export function IdeationNotice({
  locale,
  view,
  busy,
  onCreate,
}: {
  locale: Locale;
  view: IdeationView | null;
  busy: boolean;
  onCreate: () => void;
}) {
  const t = (id: string, args?: Record<string, string | number>) => translate(locale, id, args);
  if (!view) return null;
  const done = view.created.length > 0;
  if (view.missing.length === 0 && view.blocked.length === 0) {
    return done ? (
      <p className="ideation-notice" role="status">
        {t("ideation-created", { count: view.created.length })}
      </p>
    ) : null;
  }
  return (
    <div className="ideation-notice">
      {view.missing.length > 0 ? (
        <p>
          {t("ideation-missing")}{" "}
          <button type="button" disabled={busy} onClick={onCreate}>
            {t("ideation-create")}
          </button>
        </p>
      ) : null}
      {view.blocked.length > 0 ? (
        <p role="alert">
          {t("ideation-blocked")}{" "}
          {view.blocked.map((item) => (
            <AutoValue key={item}>{item}</AutoValue>
          ))}
        </p>
      ) : null}
      <p className="start-hint">{t("ideation-help")}</p>
    </div>
  );
}
