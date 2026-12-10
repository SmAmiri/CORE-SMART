import { useState } from "react";
import type { ProjectSummary } from "./generated/ProjectSummary";
import { textDirection, translate, type Locale } from "./i18n";
import { AutoValue, BidiText, PathValue } from "./bidi";

export type ProjectRowError = { id: string; key: string; reselect: boolean };

/** The project list: add an existing folder, create a new one, open, forget. */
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
  onPickLocation,
  onCreate,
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
  onPickLocation: () => Promise<string | null>;
  onCreate: (name: string, parent: string, remember: boolean) => void;
}) {
  const [remember, setRemember] = useState(false);
  const [name, setName] = useState("");
  const [parent, setParent] = useState<string | null>(null);
  const [rememberNew, setRememberNew] = useState(false);

  return (
    <section className="shell-status projects" dir={textDirection(locale)}>
      <h2>{translate(locale, "projects-title")}</h2>
      {error ? <p role="alert">{translate(locale, error)}</p> : null}
      {notice ? <p role="status">{notice}</p> : null}
      {busy ? <p role="status">{translate(locale, "projects-working")}</p> : null}

      <div className="projects-add">
        <label>
          <input
            type="checkbox"
            checked={remember}
            onChange={(event) => setRemember(event.target.checked)}
          />{" "}
          {translate(locale, "projects-remember")}
        </label>
        <p>{translate(locale, "projects-remember-help")}</p>
        <button type="button" disabled={busy} onClick={() => onAddExisting(remember)}>
          {translate(locale, "projects-add-existing")}
        </button>
      </div>

      {projects.length === 0 ? (
        <p>{translate(locale, "projects-empty")}</p>
      ) : (
        <ul className="projects-list">
          {projects.map((project) => (
            <li key={project.id} data-project={project.id}>
              <strong>
                <AutoValue>{project.name}</AutoValue>
              </strong>{" "}
              <span className="project-path-state">
                {translate(
                  locale,
                  project.path_saved ? "projects-path-saved" : "projects-path-not-saved"
                )}
              </span>{" "}
              <button
                type="button"
                disabled={busy}
                onClick={() => onOpen(project, remember)}
              >
                {translate(locale, "projects-open")}
              </button>
              {project.path_saved ? (
                <button type="button" disabled={busy} onClick={() => onForget(project)}>
                  {translate(locale, "projects-forget")}
                </button>
              ) : null}
              {rowError && rowError.id === project.id ? (
                <p role="alert">
                  {translate(locale, rowError.key)}{" "}
                  {rowError.reselect ? (
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => onReselect(project, remember)}
                    >
                      {translate(locale, "projects-choose-again")}
                    </button>
                  ) : null}
                </p>
              ) : null}
            </li>
          ))}
        </ul>
      )}

      <form
        className="projects-new"
        onSubmit={(event) => {
          event.preventDefault();
          if (parent) onCreate(name, parent, rememberNew);
        }}
      >
        <h3>{translate(locale, "projects-new-title")}</h3>
        <p>{translate(locale, "projects-new-help")}</p>
        <label>
          {translate(locale, "projects-new-name")}
          <input
            type="text"
            name="project-name"
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
        </label>
        <p>
          {translate(locale, "projects-new-location")}:{" "}
          {parent ? (
            <PathValue>{parent}</PathValue>
          ) : (
            translate(locale, "projects-new-no-location")
          )}{" "}
          <button
            type="button"
            disabled={busy}
            onClick={() => void onPickLocation().then((chosen) => chosen && setParent(chosen))}
          >
            {translate(locale, "projects-new-choose-location")}
          </button>
        </p>
        <label>
          <input
            type="checkbox"
            checked={rememberNew}
            onChange={(event) => setRememberNew(event.target.checked)}
          />{" "}
          {translate(locale, "projects-remember")}
        </label>
        <button type="submit" disabled={busy || !parent || name.trim() === ""}>
          {translate(locale, "projects-new-create")}
        </button>
      </form>
    </section>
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
