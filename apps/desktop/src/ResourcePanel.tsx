/**
 * Resource library and viewer of the ideation space (ADR-0033, proposed).
 * The library lists the files in `الهامات و منابع` (and any file the board
 * refers to that is missing); the viewer shows one resource inside the
 * application, with its note, the cards it is linked to and its actions.
 */
import { useEffect, useMemo, useState, type ReactNode } from "react";

import { PathValue } from "./bidi";
import type { ResourceContent } from "./generated/ResourceContent";
import type { ResourceView } from "./generated/ResourceView";
import { textDirection, translate, type Locale } from "./i18n";
import type { Canvas } from "./ideationCanvas";
import {
  blobUrl,
  errorCode,
  fileName,
  formatSize,
  kindOf,
  linkedCards,
  noteOf,
  referenceCount,
  resourceContent,
  resourceRows,
  sandboxedHtml,
  type ResourceKind,
} from "./ideationResources";

/** Short type badges; plain letters, so no emoji font is needed. */
const KIND_ICON: Record<ResourceKind, string> = {
  image: "IMG",
  pdf: "PDF",
  text: "TXT",
  markdown: "MD",
  word: "DOC",
  html: "WEB",
  other: "FILE",
};

export function kindIcon(kind: ResourceKind): string {
  return KIND_ICON[kind];
}

export function ResourceLibrary({
  locale,
  canvas,
  files,
  editable,
  attachLabel,
  busy,
  onAdd,
  onOpen,
  onPick,
  onCancelAttach,
}: {
  locale: Locale;
  canvas: Canvas;
  files: ResourceView[];
  editable: boolean;
  /** Text of the card a resource is being chosen for, or null. */
  attachLabel: string | null;
  busy: boolean;
  onAdd: () => void;
  onOpen: (path: string) => void;
  onPick: (path: string) => void;
  onCancelAttach: () => void;
}) {
  const t = (id: string, args?: Record<string, string | number>) => translate(locale, id, args);
  const [query, setQuery] = useState("");
  const rows = useMemo(() => resourceRows(canvas, files, query), [canvas, files, query]);
  const attaching = attachLabel !== null;
  return (
    <div className="resource-library">
      {attaching ? (
        <p className="ideation-banner resource-attach-banner" role="status">
          {t("resource-attach-pick", { card: attachLabel || t("canvas-card-empty") })}{" "}
          <button type="button" onClick={onCancelAttach}>
            {t("canvas-cancel")}
          </button>
        </p>
      ) : null}
      <p className="start-hint">{t("resource-library-help")}</p>
      <div className="resource-library-tools">
        <button type="button" className="resource-add" disabled={!editable || busy} onClick={onAdd}>
          {attaching ? t("resource-add-and-attach") : t("resource-add")}
        </button>
        <input
          type="search"
          dir="auto"
          value={query}
          placeholder={t("resource-search")}
          aria-label={t("resource-search")}
          onChange={(event) => setQuery(event.target.value)}
        />
      </div>
      {rows.length === 0 ? (
        <p className="resource-empty">{query ? t("resource-none-found") : t("resource-none")}</p>
      ) : (
        <ul className="resource-list">
          {rows.map((row) => (
            <li key={row.path} className={"resource-row" + (row.present ? "" : " is-missing")} data-resource={row.path}>
              <button
                type="button"
                disabled={attaching && (!row.present || !editable)}
                onClick={() => (attaching ? onPick(row.path) : onOpen(row.path))}
              >
                <span className={"resource-icon kind-" + row.kind} aria-hidden="true">
                  {kindIcon(row.kind)}
                </span>
                <span className="resource-name" dir="auto">
                  {row.name}
                </span>
                <span className="resource-meta">
                  {t("resource-kind-" + row.kind)}
                  {row.size !== null ? " · " : ""}
                  {row.size !== null ? <bdi dir="ltr">{formatSize(row.size)}</bdi> : null}
                  {" · "}
                  {!row.present
                    ? t("resource-missing-short")
                    : row.references
                      ? t("resource-used", { count: row.references })
                      : t("resource-unused")}
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

const IMAGE_ZOOMS = [0.25, 0.5, 0.75, 1, 1.5, 2, 3, 4];

/** Minimal, safe Markdown reading view: headings, list items and paragraphs as plain text. */
export function MarkdownText({ text }: { text: string }) {
  const blocks: ReactNode[] = [];
  let paragraph: string[] = [];
  const flush = () => {
    if (paragraph.length) {
      blocks.push(
        <p key={blocks.length} dir="auto">
          {paragraph.join(" ")}
        </p>
      );
      paragraph = [];
    }
  };
  let inCode = false;
  let code: string[] = [];
  for (const line of text.split("\n")) {
    if (line.trim().startsWith("```")) {
      if (inCode) {
        blocks.push(
          <pre key={blocks.length} dir="auto">
            {code.join("\n")}
          </pre>
        );
        code = [];
      } else flush();
      inCode = !inCode;
      continue;
    }
    if (inCode) {
      code.push(line);
      continue;
    }
    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    const item = /^\s*([-*+]|\d+[.)])\s+(.*)$/.exec(line);
    if (heading) {
      flush();
      const level = Math.min(6, heading[1].length + 2);
      const Tag = `h${level}` as "h3";
      blocks.push(
        <Tag key={blocks.length} dir="auto">
          {heading[2]}
        </Tag>
      );
    } else if (item) {
      flush();
      blocks.push(
        <p key={blocks.length} className="md-item" dir="auto">
          • {item[2]}
        </p>
      );
    } else if (!line.trim()) {
      flush();
    } else {
      paragraph.push(line.trim());
    }
  }
  if (inCode && code.length) blocks.push(<pre key={blocks.length}>{code.join("\n")}</pre>);
  flush();
  return <div className="resource-markdown">{blocks}</div>;
}

export function ResourceViewer({
  locale,
  root,
  path,
  canvas,
  present,
  editable,
  selectedCard,
  cardLabel,
  onClose,
  onNote,
  onAddCard,
  onAttach,
  onReveal,
  onOpenExternal,
  onShowFolder,
  onReplace,
  onDelete,
}: {
  locale: Locale;
  root: string;
  path: string;
  canvas: Canvas;
  present: boolean;
  editable: boolean;
  /** A selected text card the resource can be attached to, or null. */
  selectedCard: string | null;
  cardLabel: (id: string) => string;
  onClose: () => void;
  onNote: (note: string) => void;
  onAddCard: () => void;
  onAttach: (cardId: string) => void;
  onReveal: (cardId: string) => void;
  onOpenExternal: () => Promise<void>;
  onShowFolder: () => Promise<void>;
  onReplace: () => Promise<void>;
  onDelete: () => Promise<void>;
}) {
  const t = (id: string, args?: Record<string, string | number>) => translate(locale, id, args);
  const kind = kindOf(path);
  const [content, setContent] = useState<ResourceContent | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [url, setUrl] = useState<string | null>(null);
  const [zoom, setZoom] = useState<number | "fit">("fit");
  const [note, setNoteDraft] = useState(noteOf(canvas, path));
  const [confirming, setConfirming] = useState(false);
  const [working, setWorking] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const linked = linkedCards(canvas, path);
  const uses = referenceCount(canvas, path);

  useEffect(() => {
    setNoteDraft(noteOf(canvas, path));
    // Only when another resource is shown.
  }, [path]); // eslint-disable-line

  useEffect(() => {
    let live = true;
    let made: string | null = null;
    setContent(null);
    setError(null);
    setUrl(null);
    setZoom("fit");
    if (!present) {
      setError("resource-missing");
      return;
    }
    resourceContent(root, path)
      .then((value) => {
        if (!live) return;
        setContent(value);
        if (value.data && value.mime) {
          made = blobUrl(value.data, value.mime);
          setUrl(made);
        }
      })
      .catch((code) => {
        if (live) setError(errorCode(code));
      });
    return () => {
      live = false;
      if (made) URL.revokeObjectURL(made);
    };
  }, [root, path, present]);

  useEffect(() => {
    function onKey(event: KeyboardEvent): void {
      if (event.key === "Escape") onClose();
    }
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [onClose]);

  async function run(action: () => Promise<void>): Promise<void> {
    setActionError(null);
    setWorking(true);
    try {
      await action();
    } catch (code) {
      setActionError(errorCode(code));
    } finally {
      setWorking(false);
    }
  }

  function zoomStep(direction: 1 | -1): void {
    const current = zoom === "fit" ? 1 : zoom;
    const index = IMAGE_ZOOMS.indexOf(current);
    const next = IMAGE_ZOOMS[Math.min(IMAGE_ZOOMS.length - 1, Math.max(0, (index < 0 ? 3 : index) + direction))];
    setZoom(next);
  }

  let body: ReactNode;
  if (error) {
    body = (
      <div className="resource-problem" role="alert">
        <p>{t("error-" + error)}</p>
        {error === "resource-missing" && editable ? (
          <button type="button" disabled={working} onClick={() => void run(onReplace)}>
            {t("resource-relink")}
          </button>
        ) : null}
        {error !== "resource-missing" ? (
          <button type="button" onClick={() => void run(onOpenExternal)}>
            {t("resource-open-external")}
          </button>
        ) : null}
      </div>
    );
  } else if (!content) {
    body = <p className="resource-loading">{t("resource-loading")}</p>;
  } else if (content.kind === "image" && url) {
    body = (
      <div className="resource-image-view">
        <div className="resource-zoom" dir="ltr">
          <button type="button" aria-label={t("canvas-zoom-out")} onClick={() => zoomStep(-1)}>
            −
          </button>
          <span>{zoom === "fit" ? t("resource-fit") : `${Math.round(zoom * 100)}%`}</span>
          <button type="button" aria-label={t("canvas-zoom-in")} onClick={() => zoomStep(1)}>
            +
          </button>
          <button type="button" onClick={() => setZoom("fit")}>
            {t("resource-fit")}
          </button>
          <button type="button" onClick={() => setZoom(1)}>
            100%
          </button>
        </div>
        <div className={"resource-image-scroll" + (zoom === "fit" ? " is-fit" : "")}>
          <img
            src={url}
            alt={fileName(path)}
            draggable={false}
            style={zoom === "fit" ? undefined : { width: `calc(var(--natural-w, 100%) * ${zoom})` }}
            onLoad={(event) => {
              const img = event.currentTarget;
              img.style.setProperty("--natural-w", `${img.naturalWidth}px`);
            }}
            onError={() => setError("resource-damaged")}
          />
        </div>
      </div>
    );
  } else if (content.kind === "pdf" && url) {
    body = <iframe className="resource-frame" title={fileName(path)} src={url} />;
  } else if (content.kind === "html" && content.text !== null) {
    body = (
      <iframe
        className="resource-frame resource-html"
        title={fileName(path)}
        sandbox=""
        referrerPolicy="no-referrer"
        srcDoc={sandboxedHtml(content.text)}
      />
    );
  } else if (content.kind === "markdown" && content.text !== null) {
    body = <MarkdownText text={content.text} />;
  } else if (content.kind === "word" && content.text !== null) {
    body = (
      <div className="resource-markdown resource-word">
        {content.text.split("\n").map((line, index) => (
          <p key={index} dir="auto">
            {line || " "}
          </p>
        ))}
      </div>
    );
  } else if (content.text !== null) {
    body = (
      <pre className="resource-text" dir="auto">
        {content.text}
      </pre>
    );
  } else {
    body = (
      <div className="resource-problem">
        <p>{t("resource-no-preview")}</p>
        <button type="button" onClick={() => void run(onOpenExternal)}>
          {t("resource-open-external")}
        </button>
      </div>
    );
  }

  const canAttach = editable && present && selectedCard !== null && !linked.includes(selectedCard);

  return (
    <div className="resource-overlay" role="presentation" onPointerDown={(event) => event.target === event.currentTarget && onClose()}>
      <div className="resource-viewer" role="dialog" aria-modal="true" aria-label={fileName(path)} dir={textDirection(locale)}>
        <header className="resource-viewer-head">
          <span className={"resource-icon kind-" + kind} aria-hidden="true">
            {kindIcon(kind)}
          </span>
          <div className="resource-title">
            <h3 dir="auto">{fileName(path)}</h3>
            <span className="resource-meta">
              {t("resource-kind-" + kind)} · <PathValue>{path}</PathValue>
            </span>
          </div>
          <button type="button" className="resource-close" onClick={onClose}>
            {t("resource-close")}
          </button>
        </header>
        <div className="resource-viewer-body">
          <div className="resource-content">
            {body}
            {content?.truncated ? <p className="resource-truncated">{t("resource-truncated")}</p> : null}
          </div>
          <aside className="resource-side">
            <label className="resource-note">
              <span>{t("resource-note")}</span>
              <textarea
                dir="auto"
                value={note}
                disabled={!editable}
                placeholder={t("resource-note-placeholder")}
                onChange={(event) => setNoteDraft(event.target.value)}
                onBlur={() => {
                  if (note !== noteOf(canvas, path)) onNote(note);
                }}
              />
            </label>
            <div className="resource-links">
              <h4>{t("resource-linked")}</h4>
              {linked.length === 0 ? (
                <p className="start-hint">{t("resource-linked-none")}</p>
              ) : (
                <ul>
                  {linked.map((id) => (
                    <li key={id}>
                      <button type="button" className="resource-card-link" dir="auto" onClick={() => onReveal(id)}>
                        {cardLabel(id) || t("canvas-card-empty")}
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </div>
            <div className="resource-actions">
              {canAttach ? (
                <button type="button" onClick={() => onAttach(selectedCard as string)}>
                  {t("resource-attach-selected", { card: cardLabel(selectedCard as string) || t("canvas-card-empty") })}
                </button>
              ) : null}
              {editable && present ? (
                <button type="button" onClick={onAddCard}>
                  {t("resource-add-card")}
                </button>
              ) : null}
              {present ? (
                <button type="button" disabled={working} onClick={() => void run(onOpenExternal)}>
                  {t("resource-open-external")}
                </button>
              ) : null}
              {present ? (
                <button type="button" disabled={working} onClick={() => void run(onShowFolder)}>
                  {t("resource-show-folder")}
                </button>
              ) : null}
              {editable ? (
                <button type="button" disabled={working} onClick={() => void run(onReplace)}>
                  {present ? t("resource-replace") : t("resource-relink")}
                </button>
              ) : null}
              {editable && present && path.startsWith("ایده‌پردازی/الهامات و منابع/") ? (
                confirming ? (
                  <div className="resource-confirm" role="alert">
                    <p>{uses ? t("resource-delete-used", { count: uses }) : t("resource-delete-unused")}</p>
                    <button
                      type="button"
                      className="idea-danger"
                      disabled={working}
                      onClick={() => void run(async () => {
                        await onDelete();
                        setConfirming(false);
                      })}
                    >
                      {t("resource-delete-confirm")}
                    </button>
                    <button type="button" onClick={() => setConfirming(false)}>
                      {t("canvas-cancel")}
                    </button>
                  </div>
                ) : (
                  <button type="button" className="idea-danger" onClick={() => setConfirming(true)}>
                    {t("resource-delete")}
                  </button>
                )
              ) : null}
            </div>
            {actionError ? (
              <p className="ideation-alert" role="alert">
                {t("error-" + actionError)}
              </p>
            ) : null}
          </aside>
        </div>
      </div>
    </div>
  );
}
