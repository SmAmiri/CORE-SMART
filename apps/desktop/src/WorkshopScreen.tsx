import { useEffect, useRef, useState } from "react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import type { Workshop } from "./generated/Workshop";
import type { Idea } from "./generated/WorkshopIdea";
import { translate, textDirection, type Locale } from "./i18n";
import {
  workshopAddIdea,
  workshopDeleteIdea,
  workshopLoad,
  workshopNextState,
  workshopReadImportFile,
  workshopReached,
  workshopRenameIdea,
  workshopSetDescription,
  workshopSetNote,
  workshopSetTag,
  workshopWithAddedIdea,
} from "./workshop";

/** What the workshop screen knows about the loaded workshop. */
export type WorkshopState =
  | { status: "loading" }
  | { status: "ready"; workshop: Workshop }
  | { status: "error"; code: string };

const STAGE_KEYS = [
  "start",
  "categorize",
  "score",
  "choose",
  "design",
  "output",
] as const;

const LOCK_KEYS = [
  "",
  "workshop-lock-categorize",
  "workshop-lock-score",
  "workshop-lock-choose",
  "workshop-lock-design",
  "workshop-lock-output",
] as const;

const SUGGESTION_KEYS = [
  "workshop-suggestion-1",
  "workshop-suggestion-2",
  "workshop-suggestion-3",
  "workshop-suggestion-4",
] as const;

const TAG_KEYS = [
  "workshop-tag-feature",
  "workshop-tag-problem",
  "workshop-tag-output",
  "workshop-tag-raw",
] as const;

const STAGE_WIDTH = 780;
const STAGE_HEIGHT = 420;
const CORE_POINT = { left: 390, top: 200 };

function errorKey(code: string): string {
  return code.includes("project-path-not-saved")
    ? "workshop-error-path-not-saved"
    : "workshop-error-load";
}

/** Where one idea sits on the start stage: a ring around the core. */
export function ideaPoint(
  index: number,
  total: number
): { left: number; top: number } {
  const count = Math.max(total, 1);
  const angle = (index * 2 * Math.PI) / count - Math.PI / 2;
  return {
    left: CORE_POINT.left + 285 * Math.cos(angle),
    top: CORE_POINT.top + 155 * Math.sin(angle),
  };
}

/** The line from the core to one idea on the canvas. */
export function ideaLink(index: number, total: number): string {
  const point = ideaPoint(index, total);
  const midX = (CORE_POINT.left + point.left) / 2;
  return `M${CORE_POINT.left} ${CORE_POINT.top} Q${midX} ${point.top} ${point.left} ${point.top}`;
}

/** The message key and arguments for the next-work bar. */
export function nextWorkMessage(
  workshop: Workshop
): { key: string; args?: Record<string, string | number> } {
  const next = workshopNextState(workshop);
  if (next.derived >= 6) return { key: "workshop-next-all" };
  return {
    key: `workshop-next-message-${next.next}`,
    args: {
      ideas: next.counts.ideas,
      scored: next.counts.scored,
      filled: next.counts.filled_sections,
    },
  };
}

/**
 * The page itself, separated from the IPC call so a static render can pin
 * its structure without a DOM or a running Tauri shell.
 */
export function WorkshopPage({
  locale,
  projectId = "",
  projectName,
  state,
  onBack,
  onWorkshopChange,
  initialStage = 1,
}: {
  locale: Locale;
  projectId?: string;
  projectName: string;
  state: WorkshopState;
  onBack: () => void;
  onWorkshopChange?: (workshop: Workshop) => void;
  /** Testing seam only; the screen starts on stage 1 in the app. */
  initialStage?: number;
}) {
  const t = (id: string, args?: Record<string, string | number>) => translate(locale, id, args);
  const workshop = state.status === "ready" ? state.workshop : null;

  const [activeStage, setActiveStage] = useState(initialStage);
  const [selectedIdeaId, setSelectedIdeaId] = useState<string | null>(null);
  const [descDraft, setDescDraft] = useState(
    workshop ? workshop.description : ""
  );
  const [descSaved, setDescSaved] = useState(workshop ? workshop.description : "");
  const [quickDraft, setQuickDraft] = useState("");
  const [ideaDrafts, setIdeaDrafts] = useState<Record<string, string>>({});
  const [tagDrafts, setTagDrafts] = useState<Record<string, string>>({});
  const [linkDraft, setLinkDraft] = useState("");
  const [noteDraft, setNoteDraft] = useState(
    workshop ? workshop.notes.categorize ?? "" : ""
  );
  const [noteSaved, setNoteSaved] = useState(
    workshop ? workshop.notes.categorize ?? "" : ""
  );
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const loaded = useRef(workshop !== null);
  const quickInput = useRef<HTMLInputElement>(null);

  // Loading completes after the first paint in the real app; seed the
  // drafts once the workshop is in.
  useEffect(() => {
    if (state.status === "ready" && !loaded.current) {
      loaded.current = true;
      setDescDraft(state.workshop.description);
      setDescSaved(state.workshop.description);
      const note = state.workshop.notes.categorize ?? "";
      setNoteDraft(note);
      setNoteSaved(note);
    }
  }, [state]);

  const descDirty = workshop !== null && descDraft.trim() !== descSaved.trim();
  const ideaDirty = workshop
    ? workshop.ideas.some((idea) => {
        const draft = ideaDrafts[idea.id];
        return draft !== undefined && draft.trim() !== idea.text;
      })
    : false;
  const tagDirty = workshop
    ? workshop.ideas.some((idea) => {
        const draft = tagDrafts[idea.id];
        return draft !== undefined && draft.trim() !== idea.tag.trim();
      })
    : false;
  const noteDirty = workshop !== null && noteDraft.trim() !== noteSaved.trim();
  const dirty =
    descDirty ||
    ideaDirty ||
    tagDirty ||
    noteDirty ||
    quickDraft.trim() !== "" ||
    linkDraft.trim() !== "";

  // A reload or window close must not swallow text the user has not saved.
  useEffect(() => {
    if (!dirty || typeof window === "undefined") return;
    const warn = (event: BeforeUnloadEvent) => {
      event.preventDefault();
      event.returnValue = "";
    };
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [dirty]);

  function requestBack(): void {
    if (
      dirty &&
      typeof window !== "undefined" &&
      typeof window.confirm === "function" &&
      !window.confirm(t("workshop-leave-unsaved"))
    ) {
      return;
    }
    onBack();
  }

  function applySuggestion(prefix: string): void {
    setQuickDraft((current) =>
      current.trim() ? `${current.trimEnd()} ${prefix}` : prefix
    );
    quickInput.current?.focus();
  }

  async function saveDescription(): Promise<void> {
    if (!projectId || !workshop) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetDescription(
        projectId,
        descDraft.trim() ? descDraft : null
      );
      onWorkshopChange?.(updated);
      setDescDraft(updated.description);
      setDescSaved(updated.description);
      setNotice("workshop-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function addIdea(): Promise<void> {
    if (!projectId || !workshop) return;
    const text = quickDraft.trim();
    if (!text) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const created = await workshopAddIdea(projectId, text);
      onWorkshopChange?.(workshopWithAddedIdea(workshop, created));
      setQuickDraft("");
      setNotice("workshop-idea-added");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function saveIdea(idea: Idea): Promise<void> {
    if (!projectId) return;
    const text = (ideaDrafts[idea.id] ?? idea.text).trim();
    if (!text) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopRenameIdea(projectId, idea.id, text);
      onWorkshopChange?.(updated);
      setIdeaDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setNotice("workshop-idea-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function removeIdea(idea: Idea): Promise<void> {
    if (!projectId) return;
    if (
      typeof window !== "undefined" &&
      typeof window.confirm === "function" &&
      !window.confirm(t("workshop-delete-confirm"))
    ) {
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopDeleteIdea(projectId, idea.id);
      onWorkshopChange?.(updated);
      setIdeaDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setTagDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setSelectedIdeaId((current) => (current === idea.id ? null : current));
      setNotice("workshop-idea-deleted");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function setIdeaTag(idea: Idea, tag: string): Promise<void> {
    if (!projectId) return;
    const draft = tagDrafts[idea.id];
    if (
      draft !== undefined &&
      draft.trim() !== idea.tag.trim() &&
      draft.trim() !== tag.trim() &&
      typeof window !== "undefined" &&
      typeof window.confirm === "function" &&
      !window.confirm(t("workshop-discard-unsaved"))
    ) {
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetTag(projectId, idea.id, tag);
      onWorkshopChange?.(updated);
      setTagDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setNotice("workshop-tag-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function saveCustomTag(idea: Idea): Promise<void> {
    if (!projectId) return;
    const tag = (tagDrafts[idea.id] ?? idea.tag).trim();
    if (tag === idea.tag.trim()) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetTag(projectId, idea.id, tag);
      onWorkshopChange?.(updated);
      setTagDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setNotice("workshop-tag-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function addLinkIdea(): Promise<void> {
    if (!projectId || !workshop) return;
    const url = linkDraft.trim();
    if (!url) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const created = await workshopAddIdea(
        projectId,
        `${t("workshop-link-prefix")}${url}`
      );
      onWorkshopChange?.(workshopWithAddedIdea(workshop, created));
      setLinkDraft("");
      setNotice("workshop-link-added");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function importTextFile(): Promise<void> {
    if (!projectId || !workshop) return;
    setError(null);
    setNotice(null);
    setBusy(true);
    try {
      const selected = await openDialog({
        multiple: false,
        directory: false,
        filters: [{ name: "Text", extensions: ["txt", "md"] }],
      });
      const path = typeof selected === "string" ? selected : null;
      if (!path) return;
      let content: string;
      try {
        content = await workshopReadImportFile(path);
      } catch (readError: unknown) {
        const message =
          readError instanceof Error ? readError.message : String(readError);
        setError(
          message.toLowerCase().includes("larger than 1 mib")
            ? "workshop-file-too-large"
            : "workshop-import-error"
        );
        return;
      }
      const current = descDraft;
      const separator = current.trim()
        ? current.endsWith("\n")
          ? ""
          : "\n"
        : "";
      const combined = `${current}${separator}${content}`;
      setDescDraft(combined);
      try {
        const updated = await workshopSetDescription(
          projectId,
          combined.trim() ? combined : null
        );
        onWorkshopChange?.(updated);
        setDescDraft(updated.description);
        setDescSaved(updated.description);
        setNotice("workshop-file-imported");
      } catch {
        // Keep the appended draft on screen so it is not lost silently.
        setError("workshop-save-error");
      }
    } catch {
      setError("workshop-import-error");
    } finally {
      setBusy(false);
    }
  }

  async function saveNote(): Promise<void> {
    if (!projectId || !workshop) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetNote(
        projectId,
        "categorize",
        noteDraft.trim() ? noteDraft : null
      );
      onWorkshopChange?.(updated);
      const saved = updated.notes.categorize ?? "";
      setNoteDraft(saved);
      setNoteSaved(saved);
      setNotice("workshop-note-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  const reached = workshop ? workshopReached(workshop) : 1;
  const nextMessage = workshop ? nextWorkMessage(workshop) : null;
  const selectedIdea =
    workshop && selectedIdeaId
      ? workshop.ideas.find((idea) => idea.id === selectedIdeaId) ?? null
      : null;

  function renderStartPanel(current: Workshop) {
    return (
      <section className="workshop-start">
        <h2>{t("workshop-stage-start")}</h2>
        <label className="workshop-field">
          <span>{t("workshop-description-label")}</span>
          <textarea
            aria-label={t("workshop-description-label")}
            placeholder={t("workshop-description-empty")}
            value={descDraft}
            onChange={(event) => setDescDraft(event.target.value)}
          />
        </label>
        <div className="workshop-row">
          <button
            type="button"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !descDirty}
            onClick={() => void saveDescription()}
          >
            {t("workshop-save-description")}
          </button>
          {descDirty ? (
            <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
          ) : null}
        </div>

        <section className="workshop-suggestion-box">
          <b>{t("workshop-start-suggestions")}</b>
          <p>{t("workshop-start-suggestions-hint")}</p>
          <div className="workshop-chips">
            {SUGGESTION_KEYS.map((key) => (
              <button
                key={key}
                type="button"
                className="workshop-chip"
                onClick={() => applySuggestion(t(key))}
              >
                {t(key)}
              </button>
            ))}
          </div>
        </section>

        <form
          className="workshop-add-form"
          onSubmit={(event) => {
            event.preventDefault();
            void addIdea();
          }}
        >
          <h3>{t("workshop-add-idea-title")}</h3>
          <label className="workshop-field">
            <span>{t("workshop-add-idea-label")}</span>
            <input
              ref={quickInput}
              aria-label={t("workshop-add-idea-label")}
              placeholder={t("workshop-add-idea-placeholder")}
              value={quickDraft}
              onChange={(event) => setQuickDraft(event.target.value)}
            />
          </label>
          <button
            type="submit"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !quickDraft.trim()}
          >
            {t("workshop-add-idea-button")}
          </button>
        </form>

        <p className="workshop-count">
          {t("workshop-ideas-count", { count: current.ideas.length })}
        </p>
        {current.ideas.length > 0 ? (
          <p className="workshop-help">{t("workshop-ideas-hint")}</p>
        ) : null}
      </section>
    );
  }

  function renderIdeaPanel(idea: Idea) {
    const draft = ideaDrafts[idea.id] ?? idea.text;
    const ideaIsDirty = draft.trim() !== idea.text;
    return (
      <section className="workshop-idea-panel">
        <h2>{t("workshop-idea-title")}</h2>
        <label className="workshop-field">
          <span>{t("workshop-idea-text-label")}</span>
          <textarea
            aria-label={t("workshop-idea-text-label")}
            value={draft}
            onChange={(event) =>
              setIdeaDrafts((current) => ({
                ...current,
                [idea.id]: event.target.value,
              }))
            }
          />
        </label>
        {draft.trim() === "" ? (
          <p className="workshop-error">{t("workshop-idea-empty")}</p>
        ) : null}
        {ideaIsDirty ? (
          <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
        ) : null}
        <div className="workshop-row">
          <button
            type="button"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !draft.trim() || !ideaIsDirty}
            onClick={() => void saveIdea(idea)}
          >
            {t("workshop-save-idea")}
          </button>
          <button
            type="button"
            className="workshop-btn workshop-btn-danger"
            disabled={busy}
            onClick={() => void removeIdea(idea)}
          >
            {t("workshop-delete-idea")}
          </button>
        </div>
        <button
          type="button"
          className="workshop-link-button"
          onClick={() => setSelectedIdeaId(null)}
        >
          {t("workshop-back-to-start")}
        </button>
      </section>
    );
  }

  function renderCategorizePanel(current: Workshop) {
    return (
      <section className="workshop-categorize">
        <h2>{t("workshop-stage-categorize")}</h2>
        <div className="workshop-suggestion-box">
          <b>{t("workshop-categorize-suggestion")}</b>
        </div>

        {current.ideas.length === 0 ? (
          <p className="workshop-help">{t("workshop-categorize-empty")}</p>
        ) : null}

        {current.ideas.map((idea) => {
          const tagDraft = tagDrafts[idea.id] ?? idea.tag;
          const ideaTagDirty =
            tagDrafts[idea.id] !== undefined &&
            tagDraft.trim() !== idea.tag.trim();
          return (
            <div
              key={idea.id}
              className={`workshop-cat-idea${
                selectedIdeaId === idea.id ? " selected" : ""
              }`}
            >
              <b>{idea.text}</b>
              <div
                className="workshop-chips"
                role="group"
                aria-label={t("workshop-tag-suggested")}
              >
                {TAG_KEYS.map((key) => {
                  const tag = t(key);
                  return (
                    <button
                      key={key}
                      type="button"
                      className={`workshop-chip${idea.tag === tag ? " on" : ""}`}
                      aria-pressed={idea.tag === tag}
                      disabled={busy}
                      onClick={() => void setIdeaTag(idea, tag)}
                    >
                      {tag}
                    </button>
                  );
                })}
              </div>
              <label className="workshop-field">
                <span>{t("workshop-tag-custom-label")}</span>
                <input
                  aria-label={`${t("workshop-tag-custom-label")}: ${idea.text}`}
                  placeholder={t("workshop-tag-custom-placeholder")}
                  value={tagDraft}
                  onChange={(event) =>
                    setTagDrafts((drafts) => ({
                      ...drafts,
                      [idea.id]: event.target.value,
                    }))
                  }
                />
              </label>
              <div className="workshop-row">
                <button
                  type="button"
                  className="workshop-btn"
                  disabled={busy || !ideaTagDirty}
                  onClick={() => void saveCustomTag(idea)}
                >
                  {t("workshop-save-tag")}
                </button>
                {ideaTagDirty ? (
                  <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
                ) : null}
              </div>
            </div>
          );
        })}

        <section className="workshop-import">
          <h3>{t("workshop-import-title")}</h3>
          <form
            onSubmit={(event) => {
              event.preventDefault();
              void addLinkIdea();
            }}
          >
            <label className="workshop-field">
              <span>{t("workshop-link-label")}</span>
              <input
                aria-label={t("workshop-link-label")}
                placeholder={t("workshop-link-placeholder")}
                value={linkDraft}
                onChange={(event) => setLinkDraft(event.target.value)}
              />
            </label>
            <button
              type="submit"
              className="workshop-btn"
              disabled={busy || !linkDraft.trim()}
            >
              {t("workshop-add-link")}
            </button>
          </form>

          <h3>{t("workshop-file-title")}</h3>
          <p className="workshop-help">{t("workshop-file-hint")}</p>
          <button
            type="button"
            className="workshop-btn"
            disabled={busy}
            onClick={() => void importTextFile()}
          >
            {t("workshop-file-pick")}
          </button>
        </section>

        <section className="workshop-note">
          <h3>{t("workshop-note-title")}</h3>
          <label className="workshop-field">
            <textarea
              aria-label={t("workshop-note-title")}
              placeholder={t("workshop-note-placeholder")}
              value={noteDraft}
              onChange={(event) => setNoteDraft(event.target.value)}
            />
          </label>
          <div className="workshop-row">
            <button
              type="button"
              className="workshop-btn workshop-btn-primary"
              disabled={busy || !noteDirty}
              onClick={() => void saveNote()}
            >
              {t("workshop-save-note")}
            </button>
            {noteDirty ? (
              <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
            ) : null}
          </div>
        </section>
      </section>
    );
  }

  function renderStagePlaceholder(stage: number) {
    return (
      <section className="workshop-placeholder">
        <h2>{t(`workshop-stage-${STAGE_KEYS[stage - 1]}`)}</h2>
        <p>{t("workshop-stage-not-built")}</p>
        <button
          type="button"
          className="workshop-btn"
          onClick={() => {
            setActiveStage(1);
            setSelectedIdeaId(null);
          }}
        >
          {t("workshop-stage-go-start")}
        </button>
      </section>
    );
  }

  return (
    <div className="home-page workshop-page" dir={textDirection(locale)}>
      <header className="workshop-topbar">
        <h1>{t("workshop-title")}</h1>
        <button type="button" className="workshop-btn" onClick={requestBack}>
          {t("workshop-back")}
        </button>
      </header>

      {state.status === "loading" ? (
        <p role="status" className="workshop-status">
          {t("workshop-loading")}
        </p>
      ) : state.status === "error" ? (
        <p role="alert" className="workshop-error">
          {t(errorKey(state.code))}
        </p>
      ) : workshop ? (
        <>
          <nav className="workshop-steps" aria-label={t("workshop-steps-label")}>
            {STAGE_KEYS.map((key, index) => {
              const stage = index + 1;
              const unlocked = stage <= reached;
              return (
                <button
                  key={key}
                  type="button"
                  data-stage={stage}
                  className={`workshop-step${stage === activeStage ? " current" : ""}${
                    unlocked ? "" : " locked"
                  }`}
                  disabled={!unlocked}
                  aria-current={stage === activeStage ? "step" : undefined}
                  title={unlocked ? undefined : t(LOCK_KEYS[index])}
                  onClick={() => {
                    if (!unlocked) return;
                    setActiveStage(stage);
                    setSelectedIdeaId(null);
                  }}
                >
                  {stage}. {t(`workshop-stage-${key}`)}
                  {unlocked ? null : (
                    <span aria-hidden="true"> 🔒</span>
                  )}
                </button>
              );
            })}
          </nav>

          <div className="workshop-next" role="status">
            <span>
              {nextMessage
                ? t(nextMessage.key, nextMessage.args)
                : ""}
            </span>
            {reached > activeStage ? (
              <button
                type="button"
                className="workshop-btn workshop-btn-primary"
                onClick={() => {
                  setActiveStage(reached);
                  setSelectedIdeaId(null);
                }}
              >
                {t("workshop-go-stage", {
                  stage: t(`workshop-stage-${STAGE_KEYS[reached - 1]}`),
                })}
              </button>
            ) : null}
          </div>

          {error ? (
            <p role="alert" className="workshop-error">
              {t(error)}
            </p>
          ) : null}
          {notice ? (
            <p role="status" className="workshop-notice">
              {t(notice)}
            </p>
          ) : null}

          <main className="workshop-main">
            <div className="workshop-canvas-scroll">
              <div
                className="workshop-stage"
                style={{ width: STAGE_WIDTH, height: STAGE_HEIGHT }}
              >
                <svg
                  className="workshop-links"
                  width={STAGE_WIDTH}
                  height={STAGE_HEIGHT}
                  viewBox={`0 0 ${STAGE_WIDTH} ${STAGE_HEIGHT}`}
                  aria-hidden="true"
                >
                  {workshop.ideas.map((idea, index) => (
                    <path
                      key={idea.id}
                      d={ideaLink(index, workshop.ideas.length)}
                    />
                  ))}
                </svg>
                {workshop.ideas.map((idea, index) => {
                  const point = ideaPoint(index, workshop.ideas.length);
                  return (
                    <button
                      key={idea.id}
                      type="button"
                      className={`workshop-node workshop-idea-node${
                        selectedIdeaId === idea.id ? " selected" : ""
                      }`}
                      style={{ left: point.left, top: point.top }}
                      onClick={() => setSelectedIdeaId(idea.id)}
                    >
                      <span className="workshop-node-text">{idea.text}</span>
                      {reached >= 2 && idea.tag ? <small>{idea.tag}</small> : null}
                    </button>
                  );
                })}
                <button
                  type="button"
                  className={`workshop-node workshop-core${
                    selectedIdeaId === null && activeStage === 1 ? " selected" : ""
                  }`}
                  style={{ left: CORE_POINT.left, top: CORE_POINT.top }}
                  onClick={() => setSelectedIdeaId(null)}
                >
                  <b>{projectName}</b>
                  <small>{t("workshop-core-sub")}</small>
                </button>
              </div>
            </div>

            <aside
              className="workshop-side"
              aria-label={t("workshop-panel-label")}
            >
              {activeStage === 1 && selectedIdea
                ? renderIdeaPanel(selectedIdea)
                : activeStage === 1
                  ? renderStartPanel(workshop)
                  : activeStage === 2
                    ? renderCategorizePanel(workshop)
                    : renderStagePlaceholder(activeStage)}
            </aside>
          </main>
        </>
      ) : null}
    </div>
  );
}

/**
 * The project's ideation workshop screen (ADR-0036): reads the existing
 * workshop with `workshop_load` (a read never creates the file) and runs the
 * start stage. Later stages stay locked until `reached`, and their features
 * are not built here.
 */
export function WorkshopScreen({
  locale,
  projectId,
  projectName,
  onBack,
}: {
  locale: Locale;
  projectId: string;
  projectName: string;
  onBack: () => void;
}) {
  const [state, setState] = useState<WorkshopState>({ status: "loading" });

  useEffect(() => {
    let active = true;
    setState({ status: "loading" });
    if (!projectId) {
      setState({ status: "error", code: "project-not-found" });
      return () => {
        active = false;
      };
    }
    workshopLoad(projectId)
      .then((workshop) => {
        if (active) setState({ status: "ready", workshop });
      })
      .catch((error: unknown) => {
        if (!active) return;
        const code = error instanceof Error ? error.message : String(error);
        setState({ status: "error", code });
      });
    return () => {
      active = false;
    };
  }, [projectId]);

  return (
    <WorkshopPage
      locale={locale}
      projectId={projectId}
      projectName={projectName}
      state={state}
      onBack={onBack}
      onWorkshopChange={(workshop) =>
        setState({ status: "ready", workshop })
      }
    />
  );
}
