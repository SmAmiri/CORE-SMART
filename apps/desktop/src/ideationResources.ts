/**
 * Resources of the ideation space (ADR-0033, proposed): images, documents and
 * other files kept in `ایده‌پردازی/الهامات و منابع` and linked to cards.
 *
 * The board (JSON Canvas) refers to a resource by its path relative to the
 * project root, in two ways:
 * - a file card (`type: "file"`) shows the resource on the board itself;
 * - a text card lists resources attached to it in `coresmartResources`.
 * The user's note about a resource lives in the board's top-level
 * `coresmartResourceNotes`, keyed by path. Other canvas tools keep these
 * fields untouched.
 */
import { invoke } from "@tauri-apps/api/core";
import type { ResourceContent } from "./generated/ResourceContent";
import type { ResourceView } from "./generated/ResourceView";
import { CARD_W, freeSpot, newId, type Canvas, type CanvasNode } from "./ideationCanvas";

export const RESOURCES_FIELD = "coresmartResources";
export const NOTES_FIELD = "coresmartResourceNotes";
export const RESOURCES_FOLDER = "ایده‌پردازی/الهامات و منابع";

export type ResourceKind = "image" | "pdf" | "text" | "markdown" | "word" | "html" | "other";

/** Extensions offered in the file picker, by group. */
export const PICKER_GROUPS: { id: string; extensions: string[] }[] = [
  { id: "all", extensions: ["png", "jpg", "jpeg", "gif", "webp", "pdf", "txt", "md", "markdown", "csv", "json", "docx", "doc", "html", "htm", "odt", "rtf", "xlsx", "pptx"] },
  { id: "images", extensions: ["png", "jpg", "jpeg", "gif", "webp"] },
  { id: "documents", extensions: ["pdf", "txt", "md", "markdown", "docx", "doc", "html", "htm", "odt", "rtf"] },
];

/** Same rules as `ideation_resources::kind_of`. */
export function kindOf(name: string): ResourceKind {
  const ext = (name.split("/").pop() ?? "").split(".").slice(1).pop()?.toLowerCase() ?? "";
  if (["png", "jpg", "jpeg", "gif", "webp"].includes(ext)) return "image";
  if (ext === "pdf") return "pdf";
  if (ext === "md" || ext === "markdown") return "markdown";
  if (["txt", "text", "csv", "tsv", "json", "log", "xml", "yaml", "yml", "ini"].includes(ext)) return "text";
  if (ext === "docx") return "word";
  if (ext === "html" || ext === "htm") return "html";
  return "other";
}

export function fileName(path: string): string {
  return path.split("/").pop() ?? path;
}

/** Resources attached to a card. */
export function attachedTo(node: CanvasNode): string[] {
  const value = node[RESOURCES_FIELD];
  return Array.isArray(value) ? value.filter((item): item is string => typeof item === "string") : [];
}

function withAttached(node: CanvasNode, list: string[]): CanvasNode {
  const next = { ...node };
  if (list.length) next[RESOURCES_FIELD] = list;
  else delete next[RESOURCES_FIELD];
  return next;
}

/** Attach a resource to a text card (once). */
export function attach(canvas: Canvas, cardId: string, path: string): Canvas {
  return {
    ...canvas,
    nodes: canvas.nodes.map((node) => {
      if (node.id !== cardId || node.type !== "text") return node;
      const list = attachedTo(node);
      return list.includes(path) ? node : withAttached(node, [...list, path]);
    }),
  };
}

/** Remove a resource from one card; the file itself is not touched. */
export function detach(canvas: Canvas, cardId: string, path: string): Canvas {
  return {
    ...canvas,
    nodes: canvas.nodes.map((node) =>
      node.id === cardId ? withAttached(node, attachedTo(node).filter((item) => item !== path)) : node
    ),
  };
}

/** A resource card on the board, beside `near` when given. */
export function addResourceCard(
  canvas: Canvas,
  path: string,
  options: { near?: CanvasNode; id?: string } = {}
): { canvas: Canvas; id: string } {
  const id = options.id ?? newId();
  const image = kindOf(path) === "image";
  const size = { width: CARD_W, height: image ? 200 : 110 };
  const spot = options.near
    ? freeSpot(canvas, { x: options.near.x + options.near.width + 96, y: options.near.y }, size)
    : freeSpot(canvas, undefined, size);
  const node: CanvasNode = { id, type: "file", x: Math.round(spot.x), y: Math.round(spot.y), ...size, file: path };
  return { canvas: { ...canvas, nodes: [...canvas.nodes, node] }, id };
}

export interface References {
  /** Text cards the resource is attached to. */
  cards: string[];
  /** File cards that show the resource. */
  fileCards: string[];
}

export function references(canvas: Canvas, path: string): References {
  return {
    cards: canvas.nodes.filter((node) => attachedTo(node).includes(path)).map((node) => node.id),
    fileCards: canvas.nodes.filter((node) => node.type === "file" && node.file === path).map((node) => node.id),
  };
}

export function referenceCount(canvas: Canvas, path: string): number {
  const refs = references(canvas, path);
  return refs.cards.length + refs.fileCards.length;
}

/**
 * Cards linked to a resource: the cards it is attached to, plus the cards
 * connected by an edge to one of its file cards.
 */
export function linkedCards(canvas: Canvas, path: string): string[] {
  const refs = references(canvas, path);
  const fileCards = new Set(refs.fileCards);
  const out = new Set(refs.cards);
  for (const edge of canvas.edges) {
    if (fileCards.has(edge.fromNode) && !fileCards.has(edge.toNode)) out.add(edge.toNode);
    if (fileCards.has(edge.toNode) && !fileCards.has(edge.fromNode)) out.add(edge.fromNode);
  }
  const ids = new Set(canvas.nodes.filter((node) => node.type === "text").map((node) => node.id));
  return [...out].filter((id) => ids.has(id));
}

/** Every resource path the board refers to. */
export function referencedPaths(canvas: Canvas): string[] {
  const out = new Set<string>();
  for (const node of canvas.nodes) {
    if (node.type === "file" && node.file) out.add(node.file);
    for (const path of attachedTo(node)) out.add(path);
  }
  return [...out].sort();
}

function notes(canvas: Canvas): Record<string, string> {
  const value = canvas[NOTES_FIELD];
  return value && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, string>) : {};
}

export function noteOf(canvas: Canvas, path: string): string {
  const value = notes(canvas)[path];
  return typeof value === "string" ? value : "";
}

export function setNote(canvas: Canvas, path: string, note: string): Canvas {
  const next = { ...notes(canvas) };
  if (note.trim()) next[path] = note;
  else delete next[path];
  const out: Canvas = { ...canvas };
  if (Object.keys(next).length) out[NOTES_FIELD] = next;
  else delete out[NOTES_FIELD];
  return out;
}

/** Point every reference (cards, attachments, note) from one file to another. */
export function replacePath(canvas: Canvas, from: string, to: string): Canvas {
  let out: Canvas = {
    ...canvas,
    nodes: canvas.nodes.map((node) => {
      let next = node;
      if (node.type === "file" && node.file === from) next = { ...next, file: to };
      const list = attachedTo(next);
      if (list.includes(from)) {
        next = withAttached(next, [...new Set(list.map((item) => (item === from ? to : item)))]);
      }
      return next;
    }),
  };
  const note = noteOf(canvas, from);
  if (note) out = setNote(setNote(out, from, ""), to, noteOf(out, to) || note);
  return out;
}

/** Remove every reference to a file: its file cards (with their edges), its attachments and its note. */
export function removeReferences(canvas: Canvas, path: string): Canvas {
  const fileCards = new Set(references(canvas, path).fileCards);
  const out: Canvas = {
    ...canvas,
    nodes: canvas.nodes
      .filter((node) => !fileCards.has(node.id))
      .map((node) => (attachedTo(node).includes(path) ? withAttached(node, attachedTo(node).filter((item) => item !== path)) : node)),
    edges: canvas.edges.filter((edge) => !fileCards.has(edge.fromNode) && !fileCards.has(edge.toNode)),
  };
  return setNote(out, path, "");
}

export interface ResourceRow {
  path: string;
  name: string;
  kind: ResourceKind;
  size: number | null;
  /** False for a path the board refers to that is not on disk. */
  present: boolean;
  references: number;
}

/** Files on disk plus paths the board refers to that are missing, filtered by a search text. */
export function resourceRows(canvas: Canvas, files: ResourceView[], query = ""): ResourceRow[] {
  const rows = new Map<string, ResourceRow>();
  for (const file of files) {
    rows.set(file.path, {
      path: file.path,
      name: file.name,
      kind: file.kind as ResourceKind,
      size: file.size,
      present: true,
      references: referenceCount(canvas, file.path),
    });
  }
  for (const path of referencedPaths(canvas)) {
    if (rows.has(path)) continue;
    rows.set(path, { path, name: fileName(path), kind: kindOf(path), size: null, present: false, references: referenceCount(canvas, path) });
  }
  const needle = query.trim().toLowerCase();
  return [...rows.values()]
    .filter((row) => !needle || row.name.toLowerCase().includes(needle) || noteOf(canvas, row.path).toLowerCase().includes(needle))
    .sort((a, b) => Number(b.present === false) - Number(a.present === false) || a.name.localeCompare(b.name, "fa"));
}

/** Human-readable size. */
export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 102.4) / 10} KB`;
  return `${Math.round(bytes / (1024 * 102.4)) / 10} MB`;
}

/**
 * An HTML resource prepared for a sandboxed frame: no scripts (the frame has
 * no `allow-scripts`), and a content policy that blocks every network load
 * and every embedded resource except inline styles and data images.
 */
export function sandboxedHtml(html: string): string {
  const policy =
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:\">";
  return policy + html;
}

/** Bytes of base64 data as a Blob URL the webview can show. */
export function blobUrl(data: string, mime: string): string {
  const raw = atob(data);
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i += 1) bytes[i] = raw.charCodeAt(i);
  return URL.createObjectURL(new Blob([bytes], { type: mime }));
}

/** Error codes the backend returns (`ResourceError::code`). */
export const RESOURCE_ERROR_CODES = [
  "resource-not-ready",
  "resource-blocked",
  "resource-missing",
  "resource-too-large",
  "resource-unsupported",
  "resource-in-use",
  "resource-damaged",
  "resource-io",
] as const;

/** The stable code of a backend error (`resource-in-use:3` → `resource-in-use`). */
export function errorCode(error: unknown): string {
  return String(error).split(":")[0];
}

export function listResources(root: string): Promise<ResourceView[]> {
  return invoke<ResourceView[]>("ideation_resources_list", { root });
}

export function addResource(root: string, source: string): Promise<ResourceView> {
  return invoke<ResourceView>("ideation_resource_add", { root, source });
}

export function resourceContent(root: string, relative: string): Promise<ResourceContent> {
  return invoke<ResourceContent>("ideation_resource_content", { root, relative });
}

export function deleteResource(root: string, relative: string, confirmed: boolean): Promise<void> {
  return invoke<void>("ideation_resource_delete", { root, relative, confirmed });
}

export function openResourceExternally(root: string, relative: string): Promise<void> {
  return invoke<void>("ideation_resource_open", { root, relative });
}

export function showResourceFolder(root: string, relative: string): Promise<void> {
  return invoke<void>("ideation_resource_show_folder", { root, relative });
}
