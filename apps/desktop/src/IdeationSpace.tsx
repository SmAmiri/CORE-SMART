/**
 * The ideation space (ADR-0032, proposed): a free visual board of idea cards
 * beside a panel of suggestions that are always visible and never required.
 */
import { useCallback, useEffect, useMemo, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";

import { PathValue } from "./bidi";
import type { CanvasView } from "./generated/CanvasView";
import type { IdeationView } from "./generated/IdeationView";
import { textDirection, translate, type Locale } from "./i18n";
import {
  ROLES,
  addBranch,
  addGroup,
  addText,
  bounds,
  canvasImage,
  connect,
  emptyCanvas,
  loadCanvas,
  membersOf,
  moveNode,
  parseCanvas,
  removeEdge,
  removeNode,
  saveCanvas,
  serializeCanvas,
  setRole,
  suggestions,
  updateNode,
  world,
  type Canvas,
  type CanvasNode,
  type Role,
  type Suggestion,
} from "./ideationCanvas";
import { IdeationNotice } from "./ProjectsScreen";
import type { ResourceView } from "./generated/ResourceView";
import {
  PICKER_GROUPS,
  addResource,
  addResourceCard,
  attach,
  attachedTo,
  deleteResource,
  detach,
  errorCode,
  fileName,
  kindOf,
  listResources,
  openResourceExternally,
  removeReferences,
  replacePath,
  setNote,
  showResourceFolder,
} from "./ideationResources";
import { ResourceLibrary, ResourceViewer, kindIcon } from "./ResourcePanel";

const ZOOMS = [0.33, 0.5, 0.67, 0.8, 1, 1.25, 1.5];

type SaveState = "idle" | "pending" | "saving" | "saved" | "error" | "conflict";

interface Drag {
  id: string;
  startX: number;
  startY: number;
  base: Canvas;
  carried: string[];
  moved: boolean;
}

export function IdeationSpace({
  locale,
  root,
  ideation,
  ideationBusy,
  onCreateFolders,
}: {
  locale: Locale;
  root: string;
  ideation: IdeationView | null;
  ideationBusy: boolean;
  onCreateFolders: () => void;
}) {
  const t = (id: string, args?: Record<string, string | number>) => translate(locale, id, args);
  const [doc, setDoc] = useState<CanvasView | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [canvas, setCanvas] = useState<Canvas>(emptyCanvas());
  const [selected, setSelected] = useState<string | null>(null);
  const [selectedEdge, setSelectedEdge] = useState<string | null>(null);
  const [editing, setEditing] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [connectFrom, setConnectFrom] = useState<string | "pick" | null>(null);
  const [zoom, setZoom] = useState(1);
  const [saveState, setSaveState] = useState<SaveState>("idle");
  const [actionError, setActionError] = useState<string | null>(null);
  const [undo, setUndo] = useState<Canvas | null>(null);
  const [images, setImages] = useState<Record<string, string>>({});
  const [quick, setQuick] = useState("");
  const [revision, setRevision] = useState(0);
  const [files, setFiles] = useState<ResourceView[]>([]);
  const [asideTab, setAsideTab] = useState<"suggestions" | "resources">("suggestions");
  const [viewing, setViewing] = useState<string | null>(null);
  const [attachTarget, setAttachTarget] = useState<string | null>(null);
  const [resourceBusy, setResourceBusy] = useState(false);

  const hashRef = useRef<string | null>(null);
  const canvasRef = useRef<Canvas>(canvas);
  const savingRef = useRef(false);
  const againRef = useRef(false);
  const boardRef = useRef<HTMLDivElement>(null);
  const dragRef = useRef<Drag | null>(null);
  canvasRef.current = canvas;

  const spaceRef = useRef<HTMLElement>(null);
  useEffect(() => {
    spaceRef.current?.scrollIntoView?.({ block: "start" });
  }, []);

  const editable = doc?.state === "ready" || doc?.state === "absent";
  const folderReady = ideation ? ideation.missing.length === 0 && ideation.blocked.length === 0 : false;

  const reload = useCallback(() => {
    setLoadError(null);
    void loadCanvas(root)
      .then((view) => {
        setDoc(view);
        hashRef.current = view.hash;
        setCanvas(view.state === "ready" ? parseCanvas(view.text) : emptyCanvas());
        setSaveState("idle");
        setUndo(null);
      })
      .catch((code: unknown) => setLoadError(String(code)));
  }, [root]);

  // Reading the board writes nothing; reload when the folders appear.
  useEffect(() => {
    reload();
  }, [reload, folderReady]);

  const refreshFiles = useCallback(async () => {
    try {
      setFiles(await listResources(root));
    } catch {
      setFiles([]);
    }
  }, [root]);

  // Listing the resources writes nothing.
  useEffect(() => {
    void refreshFiles();
  }, [refreshFiles, folderReady]);

  // Start the view at the board's origin.
  const area = useMemo(() => world(canvas), [canvas]);
  const firstView = useRef(true);
  useEffect(() => {
    if (!doc || !boardRef.current || !firstView.current) return;
    firstView.current = false;
    const b = boardRef.current;
    b.scrollLeft = Math.max(0, (-area.originX - 60) * zoom);
    b.scrollTop = Math.max(0, (-area.originY - 60) * zoom);
  }, [doc, area, zoom]);

  // Load the images shown on the board.
  useEffect(() => {
    for (const node of canvas.nodes) {
      if (node.type !== "file" || !node.file || kindOf(node.file) !== "image" || images[node.file] !== undefined) continue;
      const file = node.file;
      setImages((current) => ({ ...current, [file]: "" }));
      void canvasImage(root, file)
        .then((url) => setImages((current) => ({ ...current, [file]: url })))
        .catch(() => setImages((current) => ({ ...current, [file]: "!" })));
    }
  }, [canvas, images, root]);

  const persist = useCallback(async () => {
    if (savingRef.current) {
      againRef.current = true;
      return;
    }
    savingRef.current = true;
    setSaveState("saving");
    try {
      const view = await saveCanvas(root, serializeCanvas(canvasRef.current), hashRef.current);
      hashRef.current = view.hash;
      setDoc((current) => (current ? { ...current, state: "ready", hash: view.hash } : view));
      setSaveState("saved");
    } catch (code) {
      setSaveState(String(code) === "canvas-conflict" ? "conflict" : "error");
      againRef.current = false;
    } finally {
      savingRef.current = false;
    }
    if (againRef.current) {
      againRef.current = false;
      void persist();
    }
  }, [root]);

  /** Save `next` right away and wait for the result (used before a file is deleted). */
  async function saveNow(next: Canvas): Promise<boolean> {
    setCanvas(next);
    canvasRef.current = next;
    while (savingRef.current) await new Promise((resolve) => window.setTimeout(resolve, 50));
    savingRef.current = true;
    setSaveState("saving");
    try {
      const view = await saveCanvas(root, serializeCanvas(next), hashRef.current);
      hashRef.current = view.hash;
      setDoc((current) => (current ? { ...current, state: "ready", hash: view.hash } : view));
      setSaveState("saved");
      return true;
    } catch (code) {
      setSaveState(String(code) === "canvas-conflict" ? "conflict" : "error");
      return false;
    } finally {
      savingRef.current = false;
    }
  }

  // Save shortly after each change made by the user.
  useEffect(() => {
    if (revision === 0) return;
    setSaveState("pending");
    const timer = window.setTimeout(() => void persist(), 600);
    return () => window.clearTimeout(timer);
  }, [revision, persist]);

  function change(next: Canvas): void {
    if (!editable || saveState === "conflict") return;
    setCanvas(next);
    setRevision((value) => value + 1);
  }

  function startEditing(node: CanvasNode): void {
    setSelected(node.id);
    setEditing(node.id);
    setDraft(node.type === "group" ? node.label ?? "" : node.text ?? "");
  }

  function commitEditing(): void {
    if (!editing) return;
    const node = canvas.nodes.find((item) => item.id === editing);
    setEditing(null);
    if (!node) return;
    const patch = node.type === "group" ? { label: draft } : { text: draft };
    const before = node.type === "group" ? node.label ?? "" : node.text ?? "";
    if (before !== draft) change(updateNode(canvas, node.id, patch));
  }

  function reveal(id: string): void {
    const node = canvasRef.current.nodes.find((item) => item.id === id);
    const board = boardRef.current;
    if (!node || !board) return;
    board.scrollLeft = Math.max(0, (node.x - area.originX) * zoom - board.clientWidth / 3);
    board.scrollTop = Math.max(0, (node.y - area.originY) * zoom - board.clientHeight / 3);
  }

  /** Show the whole board: the largest zoom step that fits, scrolled to it. */
  function fitAll(): void {
    const board = boardRef.current;
    if (!board || canvas.nodes.length === 0) return;
    const b = bounds(canvas);
    const width = b.maxX - b.minX + 80;
    const height = b.maxY - b.minY + 80;
    const fit = ZOOMS.filter((z) => width * z <= board.clientWidth && height * z <= board.clientHeight);
    const next = fit.length ? fit[fit.length - 1] : ZOOMS[0];
    setZoom(next);
    window.setTimeout(() => {
      board.scrollLeft = Math.max(0, (b.minX - area.originX - 40) * next);
      board.scrollTop = Math.max(0, (b.minY - area.originY - 40) * next);
    }, 0);
  }

  function addCard(role?: Role, text = "", at?: { x: number; y: number }): void {
    const added = addText(canvas, text, { role, at });
    change(added.canvas);
    setSelected(added.id);
    setEditing(added.id);
    setDraft(text);
    window.setTimeout(() => reveal(added.id), 0);
  }

  /** Ask the user for a file and copy it into the resources folder. */
  async function pickResource(): Promise<ResourceView | null> {
    const picked = await openDialog({
      multiple: false,
      directory: false,
      filters: [
        ...PICKER_GROUPS.map((group) => ({ name: t("resource-filter-" + group.id), extensions: group.extensions })),
        { name: t("resource-filter-any"), extensions: ["*"] },
      ],
    });
    if (typeof picked !== "string") return null;
    setResourceBusy(true);
    try {
      const added = await addResource(root, picked);
      await refreshFiles();
      return added;
    } finally {
      setResourceBusy(false);
    }
  }

  /** Add a resource: to the card being chosen for, or as its own card on the board. */
  async function handleAddResource(): Promise<void> {
    setActionError(null);
    const target = attachTarget;
    try {
      const added = await pickResource();
      if (!added) return;
      if (target) {
        change(attach(canvasRef.current, target, added.path));
        setAttachTarget(null);
        setSelected(target);
        window.setTimeout(() => reveal(target), 0);
      } else {
        const card = addResourceCard(canvasRef.current, added.path);
        change(card.canvas);
        setSelected(card.id);
        window.setTimeout(() => reveal(card.id), 0);
      }
    } catch (code) {
      setActionError(errorCode(code));
    }
  }

  function cardLabel(id: string): string {
    const node = canvasRef.current.nodes.find((item) => item.id === id);
    const text = (node?.text ?? node?.label ?? "").trim().split("\n")[0];
    return text.length > 40 ? text.slice(0, 40) + "…" : text;
  }

  function startAttach(id: string): void {
    setAttachTarget(id);
    setAsideTab("resources");
  }

  async function replaceResource(path: string): Promise<void> {
    const added = await pickResource();
    if (!added) return;
    change(replacePath(canvasRef.current, path, added.path));
    setViewing(added.path);
  }

  async function removeResource(path: string): Promise<void> {
    const refs = attachedOrShown(path);
    if (refs > 0) {
      const ok = await saveNow(removeReferences(canvasRef.current, path));
      if (!ok) throw "canvas-conflict";
    }
    await deleteResource(root, path, refs > 0);
    setUndo(null);
    setViewing(null);
    await refreshFiles();
  }

  function attachedOrShown(path: string): number {
    return canvasRef.current.nodes.filter(
      (node) => (node.type === "file" && node.file === path) || attachedTo(node).includes(path)
    ).length;
  }

  function handleSuggestion(item: Suggestion): void {
    setActionError(null);
    setConnectFrom(null);
    if (item.id === "ai") return;
    if (item.id === "group") {
      const added = addGroup(canvas, t("canvas-group-default"));
      change(added.canvas);
      setSelected(added.id);
      setEditing(added.id);
      setDraft(t("canvas-group-default"));
      window.setTimeout(() => reveal(added.id), 0);
      return;
    }
    if (item.id === "connect") {
      setConnectFrom(selected && canvas.nodes.some((node) => node.id === selected) ? selected : "pick");
      return;
    }
    if (item.id === "image") {
      setAttachTarget(null);
      void handleAddResource();
      return;
    }
    const role = item.id as Role;
    if ((role === "main-idea" || role === "vision" || role === "scope") && item.focus) {
      const node = canvas.nodes.find((entry) => entry.id === item.focus);
      if (node) {
        reveal(node.id);
        startEditing(node);
      }
      return;
    }
    addCard(role);
  }

  function pickForConnect(id: string): boolean {
    if (!connectFrom) return false;
    if (connectFrom === "pick") {
      setConnectFrom(id);
      setSelected(id);
      return true;
    }
    if (connectFrom !== id) change(connect(canvas, connectFrom, id));
    setConnectFrom(null);
    setSelected(id);
    return true;
  }

  function onNodePointerDown(event: ReactPointerEvent<HTMLDivElement>, node: CanvasNode): void {
    const target = event.target as HTMLElement;
    if (target.closest("button, textarea, input, select, a")) return;
    if (event.button !== 0) return;
    event.stopPropagation();
    setSelectedEdge(null);
    if (!editable || editing === node.id) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    dragRef.current = {
      id: node.id,
      startX: event.clientX,
      startY: event.clientY,
      base: canvas,
      carried: node.type === "group" ? membersOf(canvas, node.id) : [],
      moved: false,
    };
  }

  function onNodePointerMove(event: ReactPointerEvent<HTMLDivElement>): void {
    const drag = dragRef.current;
    if (!drag) return;
    const dx = (event.clientX - drag.startX) / zoom;
    const dy = (event.clientY - drag.startY) / zoom;
    if (!drag.moved && Math.abs(dx) + Math.abs(dy) < 4) return;
    drag.moved = true;
    setCanvas(moveNode(drag.base, drag.id, dx, dy, drag.carried));
  }

  function onNodePointerUp(node: CanvasNode): void {
    const drag = dragRef.current;
    dragRef.current = null;
    if (drag?.moved) {
      setRevision((value) => value + 1);
      return;
    }
    if (pickForConnect(node.id)) return;
    setSelected(node.id);
  }

  function onBoardDoubleClick(event: React.MouseEvent<HTMLDivElement>): void {
    if (!editable) return;
    const target = event.target as HTMLElement;
    if (!target.classList.contains("ideation-plane")) return;
    const rect = target.getBoundingClientRect();
    const x = (event.clientX - rect.left) / zoom + area.originX - 40;
    const y = (event.clientY - rect.top) / zoom + area.originY - 30;
    addCard(undefined, "", { x: Math.round(x), y: Math.round(y) });
  }

  useEffect(() => {
    function onKey(event: KeyboardEvent): void {
      if (event.key === "Escape") {
        setConnectFrom(null);
        setSelectedEdge(null);
      }
    }
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, []);

  const items = suggestions(canvas, false);
  const cards = canvas.nodes.filter((node) => node.type !== "group");
  const groups = canvas.nodes.filter((node) => node.type === "group");
  const byId = new Map(canvas.nodes.map((node) => [node.id, node]));

  function suggestionStatus(item: Suggestion): string {
    if (item.id === "ai") return t("canvas-suggest-ai-status");
    if (item.id === "connect" && !item.available) return t("canvas-suggest-connect-needs");
    if (item.id === "main-idea" || item.id === "vision" || item.id === "scope") {
      return item.count > 0 ? t("canvas-suggest-present") : t("canvas-suggest-" + item.id + "-hint");
    }
    return t("canvas-suggest-" + item.id + "-hint");
  }

  function renderNode(node: CanvasNode) {
    const isEditing = editing === node.id;
    const isSelected = selected === node.id;
    const role = node.coresmartRole;
    const style = {
      left: node.x - area.originX,
      top: node.y - area.originY,
      width: node.width,
      height: node.height,
    };
    const classes = [
      "idea-node",
      "idea-" + node.type,
      node.color ? "idea-color-" + node.color : "",
      isSelected ? "is-selected" : "",
      connectFrom && connectFrom !== "pick" && connectFrom === node.id ? "is-connect-source" : "",
    ]
      .filter(Boolean)
      .join(" ");
    return (
      <div
        key={node.id}
        className={classes}
        style={style}
        data-node-id={node.id}
        data-role={role ?? ""}
        onPointerDown={(event) => onNodePointerDown(event, node)}
        onPointerMove={onNodePointerMove}
        onPointerUp={() => onNodePointerUp(node)}
        onDoubleClick={(event) => {
          event.stopPropagation();
          if (node.type === "file" && node.file) setViewing(node.file);
          else if (editable && (node.type === "text" || node.type === "group")) startEditing(node);
        }}
      >
        {node.type === "group" ? (
          isEditing ? (
            <input
              className="idea-group-input"
              dir="auto"
              autoFocus
              value={draft}
              aria-label={t("canvas-group-label")}
              onChange={(event) => setDraft(event.target.value)}
              onBlur={commitEditing}
              onKeyDown={(event) => {
                if (event.key === "Enter") commitEditing();
              }}
            />
          ) : (
            <span className="idea-group-label" dir="auto">
              {node.label || t("canvas-group-default")}
            </span>
          )
        ) : null}
        {node.type === "text" ? (
          <>
            {editable && isSelected ? (
              <select
                className="idea-role"
                aria-label={t("canvas-role-label")}
                value={role ?? ""}
                onChange={(event) => change(setRole(canvas, node.id, (event.target.value || null) as Role | null))}
              >
                <option value="">{t("canvas-role-free")}</option>
                {ROLES.map((item) => (
                  <option key={item} value={item}>
                    {t("canvas-role-" + item)}
                  </option>
                ))}
              </select>
            ) : role ? (
              <span className="idea-role-tag">{t("canvas-role-" + role)}</span>
            ) : null}
            {isEditing ? (
              <textarea
                className="idea-text-input"
                dir="auto"
                autoFocus
                value={draft}
                placeholder={t("canvas-card-placeholder")}
                aria-label={t("canvas-card-text")}
                onChange={(event) => setDraft(event.target.value)}
                onBlur={commitEditing}
                onKeyDown={(event) => {
                  if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) commitEditing();
                  if (event.key === "Escape") setEditing(null);
                }}
              />
            ) : (
              <div className="idea-body" dir="auto">
                {node.text ? node.text : <span className="idea-placeholder">{t("canvas-card-empty")}</span>}
              </div>
            )}
            {attachedTo(node).length ? (
              <ul className="idea-attachments" aria-label={t("resource-attached")}>
                {attachedTo(node).map((path) => (
                  <li key={path} className={files.some((file) => file.path === path) ? "" : "is-missing"}>
                    <button type="button" className="idea-chip" title={path} onClick={() => setViewing(path)}>
                      <span className="chip-kind" aria-hidden="true">{kindIcon(kindOf(path))}</span> <bdi>{fileName(path)}</bdi>
                    </button>
                    {editable && isSelected ? (
                      <button
                        type="button"
                        className="idea-chip-remove"
                        aria-label={t("resource-detach")}
                        title={t("resource-detach")}
                        onClick={() => change(detach(canvas, node.id, path))}
                      >
                        ×
                      </button>
                    ) : null}
                  </li>
                ))}
              </ul>
            ) : null}
          </>
        ) : null}
        {node.type === "file" && node.file && kindOf(node.file) !== "image" ? (
          <button
            type="button"
            className={"idea-resource" + (files.some((file) => file.path === node.file) ? "" : " is-missing")}
            onClick={() => setViewing(node.file as string)}
            onDoubleClick={(event) => event.stopPropagation()}
          >
            <span className={"idea-resource-icon resource-icon kind-" + kindOf(node.file)} aria-hidden="true">
              {kindIcon(kindOf(node.file))}
            </span>
            <span className="idea-resource-name" dir="auto">
              {fileName(node.file)}
            </span>
            <span className="idea-resource-kind">
              {files.some((file) => file.path === node.file) ? t("resource-kind-" + kindOf(node.file)) : t("resource-missing-short")}
            </span>
          </button>
        ) : null}
        {node.type === "file" && (!node.file || kindOf(node.file) === "image") ? (
          <figure className="idea-image">
            {node.file && images[node.file] && images[node.file] !== "!" ? (
              <img src={images[node.file]} alt={node.file.split("/").pop() ?? ""} draggable={false} />
            ) : (
              <span className="idea-placeholder">
                {node.file && images[node.file] === "!" ? t("canvas-image-missing") : t("canvas-image-loading")}
              </span>
            )}
            <figcaption dir="auto">{node.file?.split("/").pop()}</figcaption>
          </figure>
        ) : null}
        {node.type === "link" ? (
          <div className="idea-body" dir="ltr">
            {node.url}
          </div>
        ) : null}
        {editable && isSelected && !isEditing ? (
          <div className="idea-actions">
            {node.type === "text" || node.type === "group" ? (
              <button type="button" onClick={() => startEditing(node)}>
                {t("canvas-action-edit")}
              </button>
            ) : null}
            {node.type !== "group" ? (
              <button
                type="button"
                onClick={() => {
                  const added = addBranch(canvas, node.id, "");
                  change(added.canvas);
                  setSelected(added.id);
                  setEditing(added.id);
                  setDraft("");
                }}
              >
                {t("canvas-action-branch")}
              </button>
            ) : null}
            {node.type !== "group" ? (
              <button type="button" onClick={() => setConnectFrom(node.id)}>
                {t("canvas-action-connect")}
              </button>
            ) : null}
            {node.type === "text" ? (
              <button type="button" onClick={() => startAttach(node.id)}>
                {t("resource-action-attach")}
              </button>
            ) : null}
            {node.type === "file" && node.file ? (
              <button type="button" onClick={() => setViewing(node.file as string)}>
                {t("resource-action-open")}
              </button>
            ) : null}
            <button
              type="button"
              className="idea-danger"
              onClick={() => {
                setUndo(canvas);
                change(removeNode(canvas, node.id));
                setSelected(null);
              }}
            >
              {t("canvas-action-remove")}
            </button>
          </div>
        ) : null}
      </div>
    );
  }

  const saveLabel =
    saveState === "saving" || saveState === "pending"
      ? t("canvas-saving")
      : saveState === "saved"
        ? t("canvas-saved")
        : saveState === "error"
          ? t("canvas-save-error")
          : "";

  return (
    <section ref={spaceRef} className="ideation-space" dir={textDirection(locale)} aria-label={t("canvas-title")}>
      <header className="ideation-head">
        <div>
          <h2>{t("canvas-title")}</h2>
          <p className="ideation-lead">{t("canvas-lead")}</p>
        </div>
        <div className="ideation-tools">
          <span className="ideation-save" role="status">
            {saveLabel}
          </span>
          {undo ? (
            <button
              type="button"
              onClick={() => {
                change(undo);
                setUndo(null);
              }}
            >
              {t("canvas-undo")}
            </button>
          ) : null}
          <button type="button" disabled={canvas.nodes.length === 0} onClick={fitAll}>
            {t("canvas-fit")}
          </button>
          <button
            type="button"
            aria-label={t("canvas-zoom-out")}
            disabled={zoom <= ZOOMS[0]}
            onClick={() => setZoom(ZOOMS[Math.max(0, ZOOMS.indexOf(zoom) - 1)])}
          >
            −
          </button>
          <span className="ideation-zoom" dir="ltr">
            {Math.round(zoom * 100)}%
          </span>
          <button
            type="button"
            aria-label={t("canvas-zoom-in")}
            disabled={zoom >= ZOOMS[ZOOMS.length - 1]}
            onClick={() => setZoom(ZOOMS[Math.min(ZOOMS.length - 1, ZOOMS.indexOf(zoom) + 1)])}
          >
            +
          </button>
        </div>
      </header>

      {doc?.state === "no-folder" ? (
        <div className="ideation-alert">
          <p>{t("canvas-needs-folders")}</p>
          <IdeationNotice locale={locale} view={ideation} busy={ideationBusy} onCreate={onCreateFolders} />
        </div>
      ) : null}
      {doc?.state === "invalid" || doc?.state === "blocked" ? (
        <p className="ideation-alert" role="alert">
          {t("canvas-" + doc.state)} <PathValue>{doc.file}</PathValue>
        </p>
      ) : null}
      {saveState === "conflict" ? (
        <p className="ideation-alert" role="alert">
          {t("canvas-conflict")}{" "}
          <button type="button" onClick={reload}>
            {t("canvas-reload")}
          </button>
        </p>
      ) : null}
      {loadError || actionError ? (
        <p className="ideation-alert" role="alert">
          {t("error-" + (actionError ?? loadError))}
        </p>
      ) : null}
      {connectFrom ? (
        <p className="ideation-banner" role="status">
          {t(connectFrom === "pick" ? "canvas-connect-pick-first" : "canvas-connect-pick-second")}{" "}
          <button type="button" onClick={() => setConnectFrom(null)}>
            {t("canvas-cancel")}
          </button>
        </p>
      ) : null}

      <div className="ideation-layout">
        <aside className="ideation-suggestions" aria-label={t("canvas-suggestions")}>
          <div className="ideation-tabs" role="tablist">
            <button
              type="button"
              role="tab"
              aria-selected={asideTab === "suggestions"}
              className={asideTab === "suggestions" ? "is-current" : ""}
              onClick={() => {
                setAsideTab("suggestions");
                setAttachTarget(null);
              }}
            >
              {t("canvas-suggestions")}
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={asideTab === "resources"}
              className={asideTab === "resources" ? "is-current" : ""}
              onClick={() => setAsideTab("resources")}
            >
              {t("resource-tab")}
            </button>
          </div>
          {asideTab === "resources" ? (
            <ResourceLibrary
              locale={locale}
              canvas={canvas}
              files={files}
              editable={editable && saveState !== "conflict"}
              attachLabel={attachTarget ? cardLabel(attachTarget) : null}
              busy={resourceBusy}
              onAdd={() => void handleAddResource()}
              onOpen={(path) => setViewing(path)}
              onPick={(path) => {
                if (!attachTarget) return;
                change(attach(canvas, attachTarget, path));
                setSelected(attachTarget);
                reveal(attachTarget);
                setAttachTarget(null);
              }}
              onCancelAttach={() => setAttachTarget(null)}
            />
          ) : (
          <>
          <p className="start-hint">{t("canvas-suggestions-help")}</p>
          <ul>
            {items.map((item) => (
              <li key={item.id} className={"suggestion suggestion-" + item.id}>
                <button
                  type="button"
                  disabled={!editable || !item.available || saveState === "conflict"}
                  onClick={() => handleSuggestion(item)}
                >
                  <span className="suggestion-title">{t("canvas-suggest-" + item.id)}</span>
                  <span className="suggestion-status">{suggestionStatus(item)}</span>
                </button>
              </li>
            ))}
          </ul>
          </>
          )}
        </aside>

        <div className="ideation-stage">
        <div
          className="ideation-board"
          ref={boardRef}
          dir="ltr"
          onPointerDown={(event) => {
            if ((event.target as HTMLElement).classList.contains("ideation-plane")) {
              setSelected(null);
              setSelectedEdge(null);
            }
          }}
          onDoubleClick={onBoardDoubleClick}
        >
          <div className="ideation-world" style={{ width: area.width * zoom, height: area.height * zoom }}>
            <div
              className="ideation-plane"
              style={{ width: area.width, height: area.height, transform: `scale(${zoom})` }}
            >
              <svg className="ideation-edges" width={area.width} height={area.height} aria-hidden="false">
                {canvas.edges.map((edge) => {
                  const a = byId.get(edge.fromNode);
                  const b = byId.get(edge.toNode);
                  if (!a || !b) return null;
                  const x1 = a.x + a.width / 2 - area.originX;
                  const y1 = a.y + a.height / 2 - area.originY;
                  const x2 = b.x + b.width / 2 - area.originX;
                  const y2 = b.y + b.height / 2 - area.originY;
                  return (
                    <g key={edge.id} data-edge-id={edge.id}>
                      <line className={"idea-edge" + (selectedEdge === edge.id ? " is-selected" : "")} x1={x1} y1={y1} x2={x2} y2={y2} />
                      <line
                        className="idea-edge-hit"
                        x1={x1}
                        y1={y1}
                        x2={x2}
                        y2={y2}
                        onPointerDown={(event) => {
                          event.stopPropagation();
                          setSelectedEdge(edge.id);
                          setSelected(null);
                        }}
                      />
                    </g>
                  );
                })}
              </svg>
              {groups.map(renderNode)}
              {cards.map(renderNode)}
              {canvas.edges.map((edge) => {
                if (edge.id !== selectedEdge || !editable) return null;
                const a = byId.get(edge.fromNode);
                const b = byId.get(edge.toNode);
                if (!a || !b) return null;
                return (
                  <button
                    key={edge.id}
                    type="button"
                    className="idea-edge-remove"
                    style={{
                      left: (a.x + a.width / 2 + b.x + b.width / 2) / 2 - area.originX,
                      top: (a.y + a.height / 2 + b.y + b.height / 2) / 2 - area.originY,
                    }}
                    onClick={() => {
                      change(removeEdge(canvas, edge.id));
                      setSelectedEdge(null);
                    }}
                  >
                    {t("canvas-edge-remove")}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
          {editable && canvas.nodes.length === 0 ? (
            <div className="ideation-empty" dir={textDirection(locale)}>
              <p className="ideation-empty-title">{t("canvas-empty-title")}</p>
              <p>{t("canvas-empty-body")}</p>
              <div className="ideation-quick">
                <input
                  dir="auto"
                  value={quick}
                  placeholder={t("canvas-quick-placeholder")}
                  aria-label={t("canvas-quick-placeholder")}
                  onChange={(event) => setQuick(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" && quick.trim()) {
                      const added = addText(canvas, quick.trim());
                      change(added.canvas);
                      setQuick("");
                    }
                  }}
                />
                <button
                  type="button"
                  disabled={!quick.trim()}
                  onClick={() => {
                    const added = addText(canvas, quick.trim());
                    change(added.canvas);
                    setQuick("");
                  }}
                >
                  {t("canvas-quick-add")}
                </button>
              </div>
            </div>
          ) : null}
        </div>
      </div>
      {viewing ? (
        <ResourceViewer
          locale={locale}
          root={root}
          path={viewing}
          canvas={canvas}
          present={files.some((file) => file.path === viewing)}
          editable={editable && saveState !== "conflict"}
          selectedCard={selected && canvas.nodes.some((node) => node.id === selected && node.type === "text") ? selected : null}
          cardLabel={cardLabel}
          onClose={() => setViewing(null)}
          onNote={(note) => change(setNote(canvasRef.current, viewing, note))}
          onAddCard={() => {
            const near = selected ? canvas.nodes.find((node) => node.id === selected) : undefined;
            const added = addResourceCard(canvas, viewing, { near });
            let next = added.canvas;
            if (near && near.type === "text") next = connect(next, near.id, added.id);
            change(next);
            setViewing(null);
            setSelected(added.id);
            window.setTimeout(() => reveal(added.id), 0);
          }}
          onAttach={(cardId) => change(attach(canvasRef.current, cardId, viewing))}
          onReveal={(cardId) => {
            setViewing(null);
            setSelected(cardId);
            window.setTimeout(() => reveal(cardId), 0);
          }}
          onOpenExternal={() => openResourceExternally(root, viewing)}
          onShowFolder={() => showResourceFolder(root, viewing)}
          onReplace={() => replaceResource(viewing)}
          onDelete={() => removeResource(viewing)}
        />
      ) : null}
      <p className="ideation-foot">
        {t("canvas-file-note")} <PathValue>{doc?.file ?? "ایده‌پردازی/بوم ایده‌ها.canvas"}</PathValue>
      </p>
    </section>
  );
}
