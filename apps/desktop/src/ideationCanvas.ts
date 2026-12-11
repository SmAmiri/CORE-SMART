/**
 * Pure board logic for the ideation canvas (ADR-0032, proposed).
 *
 * The board is a JSON Canvas 1.0 document (https://jsoncanvas.org). Fields
 * this module does not know are carried through untouched, so a board edited
 * in another canvas tool keeps its extras.
 */
import { invoke } from "@tauri-apps/api/core";
import type { CanvasView } from "./generated/CanvasView";

export type NodeType = "text" | "file" | "group" | "link";

/**
 * Optional label the user may give a card. No role is required and none is
 * created for the user; a card without one is a free card.
 */
export type Role = "main-idea" | "vision" | "scope" | "idea" | "question";
export const ROLES: Role[] = ["main-idea", "vision", "scope", "idea", "question"];

/** JSON Canvas preset colours per role ("1" red … "6" purple). */
export const ROLE_COLOR: Record<Role, string> = {
  "main-idea": "4",
  vision: "5",
  scope: "3",
  idea: "2",
  question: "6",
};

export interface CanvasNode {
  id: string;
  type: NodeType;
  x: number;
  y: number;
  width: number;
  height: number;
  color?: string;
  text?: string;
  file?: string;
  url?: string;
  label?: string;
  coresmartRole?: Role;
  [extra: string]: unknown;
}

export interface CanvasEdge {
  id: string;
  fromNode: string;
  toNode: string;
  label?: string;
  [extra: string]: unknown;
}

export interface Canvas {
  nodes: CanvasNode[];
  edges: CanvasEdge[];
  [extra: string]: unknown;
}

export const CARD_W = 260;
export const CARD_H = 140;
export const GROUP_W = 640;
export const GROUP_H = 400;
const GAP = 48;
const COLUMNS = 4;

export function emptyCanvas(): Canvas {
  return { nodes: [], edges: [] };
}

/** Parse a board's text; an empty or missing text is an empty board. */
export function parseCanvas(text: string | null | undefined): Canvas {
  if (!text || !text.trim()) return emptyCanvas();
  const raw = JSON.parse(text) as Partial<Canvas>;
  return {
    ...raw,
    nodes: Array.isArray(raw.nodes) ? raw.nodes : [],
    edges: Array.isArray(raw.edges) ? raw.edges : [],
  } as Canvas;
}

export function serializeCanvas(canvas: Canvas): string {
  return JSON.stringify(canvas, null, 2) + "\n";
}

/** 16 hex characters, as JSON Canvas tools use. */
export function newId(random: () => number = Math.random): string {
  let out = "";
  for (let i = 0; i < 16; i += 1) out += Math.floor(random() * 16).toString(16);
  return out;
}

function overlaps(a: { x: number; y: number; width: number; height: number }, b: CanvasNode): boolean {
  return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
}

/**
 * A free spot for a new card: right of the given point when one is given,
 * else to the side of the existing cards, never on top of a card.
 */
export function freeSpot(
  canvas: Canvas,
  near?: { x: number; y: number },
  size = { width: CARD_W, height: CARD_H }
): { x: number; y: number } {
  const cards = canvas.nodes.filter((node) => node.type !== "group");
  const free = (x: number, y: number) => !cards.some((node) => overlaps({ x, y, ...size }, node));
  if (near) {
    // Beside the requested point: right first, then further down.
    for (let row = 0; row < 40; row += 1) {
      for (let col = 0; col < 4; col += 1) {
        const x = near.x + col * (size.width + GAP);
        const y = near.y + row * (size.height + GAP);
        if (free(x, y)) return { x, y };
      }
    }
    return near;
  }
  // A loose grid of four columns from the origin, first free slot.
  for (let row = 0; row < 400; row += 1) {
    for (let col = 0; col < COLUMNS; col += 1) {
      const x = col * (CARD_W + GAP * 2);
      const y = row * (CARD_H + GAP * 2);
      if (free(x, y)) return { x, y };
    }
  }
  const b = bounds(canvas);
  return { x: b.minX, y: b.maxY + GAP };
}

export function addText(
  canvas: Canvas,
  text: string,
  options: { role?: Role; at?: { x: number; y: number }; id?: string } = {}
): { canvas: Canvas; id: string } {
  const id = options.id ?? newId();
  const spot = options.at ?? freeSpot(canvas);
  const node: CanvasNode = { id, type: "text", x: Math.round(spot.x), y: Math.round(spot.y), width: CARD_W, height: CARD_H, text };
  if (options.role) {
    node.coresmartRole = options.role;
    node.color = ROLE_COLOR[options.role];
  }
  return { canvas: { ...canvas, nodes: [...canvas.nodes, node] }, id };
}

export function addImage(canvas: Canvas, file: string, id = newId()): { canvas: Canvas; id: string } {
  const spot = freeSpot(canvas, undefined, { width: CARD_W, height: 200 });
  const node: CanvasNode = { id, type: "file", x: spot.x, y: spot.y, width: CARD_W, height: 200, file };
  return { canvas: { ...canvas, nodes: [...canvas.nodes, node] }, id };
}

export function addGroup(canvas: Canvas, label: string, id = newId()): { canvas: Canvas; id: string } {
  const b = canvas.nodes.length ? bounds(canvas) : { minX: 0, maxX: 0, minY: 0, maxY: 0 };
  const node: CanvasNode = {
    id,
    type: "group",
    x: canvas.nodes.length ? b.maxX + GAP * 2 : 0,
    y: canvas.nodes.length ? b.minY : 0,
    width: GROUP_W,
    height: GROUP_H,
    label,
  };
  // Groups sit behind cards, so they come first.
  return { canvas: { ...canvas, nodes: [node, ...canvas.nodes] }, id };
}

/** A new card branching from `fromId`, connected to it. */
export function addBranch(canvas: Canvas, fromId: string, text: string): { canvas: Canvas; id: string } {
  const from = canvas.nodes.find((node) => node.id === fromId);
  if (!from) return addText(canvas, text);
  const siblings = canvas.edges.filter((edge) => edge.fromNode === fromId).length;
  const at = freeSpot(canvas, { x: from.x + from.width + GAP * 2, y: from.y + siblings * (CARD_H + GAP) - GAP });
  const added = addText(canvas, text, { at });
  return { canvas: connect(added.canvas, fromId, added.id), id: added.id };
}

export function updateNode(canvas: Canvas, id: string, patch: Partial<CanvasNode>): Canvas {
  return { ...canvas, nodes: canvas.nodes.map((node) => (node.id === id ? { ...node, ...patch } : node)) };
}

export function setRole(canvas: Canvas, id: string, role: Role | null): Canvas {
  return {
    ...canvas,
    nodes: canvas.nodes.map((node) => {
      if (node.id !== id) return node;
      const next = { ...node };
      if (role) {
        next.coresmartRole = role;
        next.color = ROLE_COLOR[role];
      } else {
        delete next.coresmartRole;
        delete next.color;
      }
      return next;
    }),
  };
}

export function removeNode(canvas: Canvas, id: string): Canvas {
  return {
    ...canvas,
    nodes: canvas.nodes.filter((node) => node.id !== id),
    edges: canvas.edges.filter((edge) => edge.fromNode !== id && edge.toNode !== id),
  };
}

export function connect(canvas: Canvas, from: string, to: string, id = newId()): Canvas {
  if (from === to) return canvas;
  const exists = canvas.edges.some(
    (edge) => (edge.fromNode === from && edge.toNode === to) || (edge.fromNode === to && edge.toNode === from)
  );
  if (exists) return canvas;
  return { ...canvas, edges: [...canvas.edges, { id, fromNode: from, toNode: to }] };
}

export function removeEdge(canvas: Canvas, id: string): Canvas {
  return { ...canvas, edges: canvas.edges.filter((edge) => edge.id !== id) };
}

function centerInside(node: CanvasNode, group: CanvasNode): boolean {
  const cx = node.x + node.width / 2;
  const cy = node.y + node.height / 2;
  return cx >= group.x && cx <= group.x + group.width && cy >= group.y && cy <= group.y + group.height;
}

/** Cards whose centre lies inside the group. */
export function membersOf(canvas: Canvas, groupId: string): string[] {
  const group = canvas.nodes.find((node) => node.id === groupId && node.type === "group");
  if (!group) return [];
  return canvas.nodes.filter((node) => node.id !== groupId && node.type !== "group" && centerInside(node, group)).map((node) => node.id);
}

/** Move a node; a group carries the cards inside it. */
export function moveNode(canvas: Canvas, id: string, dx: number, dy: number, carried?: string[]): Canvas {
  const node = canvas.nodes.find((item) => item.id === id);
  if (!node) return canvas;
  const moving = new Set([id, ...(node.type === "group" ? carried ?? membersOf(canvas, id) : [])]);
  return {
    ...canvas,
    nodes: canvas.nodes.map((item) =>
      moving.has(item.id) ? { ...item, x: Math.round(item.x + dx), y: Math.round(item.y + dy) } : item
    ),
  };
}

export function bounds(canvas: Canvas): { minX: number; minY: number; maxX: number; maxY: number } {
  if (canvas.nodes.length === 0) return { minX: 0, minY: 0, maxX: 0, maxY: 0 };
  return {
    minX: Math.min(...canvas.nodes.map((node) => node.x)),
    minY: Math.min(...canvas.nodes.map((node) => node.y)),
    maxX: Math.max(...canvas.nodes.map((node) => node.x + node.width)),
    maxY: Math.max(...canvas.nodes.map((node) => node.y + node.height)),
  };
}

/**
 * The drawing area: the cards' extent plus a generous margin, never smaller
 * than the viewport, so the board grows as ideas are added.
 */
export function world(canvas: Canvas, margin = 480, min = { width: 1200, height: 800 }) {
  const b = bounds(canvas);
  const originX = Math.min(0, b.minX) - margin;
  const originY = Math.min(0, b.minY) - margin;
  const width = Math.max(min.width, Math.max(b.maxX, 0) - originX + margin);
  const height = Math.max(min.height, Math.max(b.maxY, 0) - originY + margin);
  return { originX, originY, width, height };
}

export type SuggestionId =
  | "main-idea"
  | "vision"
  | "scope"
  | "idea"
  | "question"
  | "group"
  | "connect"
  | "image"
  | "ai";

export interface Suggestion {
  id: SuggestionId;
  /** How many cards already carry this role (for role suggestions). */
  count: number;
  /** First card with this role, so the suggestion can show it. */
  focus?: string;
  /** False when the suggestion cannot act right now. */
  available: boolean;
}

/** Every suggestion, always shown; none is a required step. */
export function suggestions(canvas: Canvas, aiAvailable = false): Suggestion[] {
  const cards = canvas.nodes.filter((node) => node.type !== "group");
  const role = (id: Role): Suggestion => {
    const matching = cards.filter((node) => node.coresmartRole === id);
    return { id, count: matching.length, focus: matching[0]?.id, available: true };
  };
  return [
    role("main-idea"),
    role("vision"),
    role("scope"),
    role("idea"),
    role("question"),
    { id: "group", count: canvas.nodes.filter((node) => node.type === "group").length, available: true },
    { id: "connect", count: canvas.edges.length, available: cards.length >= 2 },
    { id: "image", count: cards.filter((node) => node.type === "file").length, available: true },
    { id: "ai", count: 0, available: aiAvailable },
  ];
}

/** Error codes the backend returns (canvas.rs `CanvasError::code`). */
export const CANVAS_ERROR_CODES = [
  "canvas-not-ready",
  "canvas-blocked",
  "canvas-conflict",
  "canvas-invalid",
  "canvas-too-large",
  "canvas-unsupported",
  "canvas-io",
] as const;

export function loadCanvas(root: string): Promise<CanvasView> {
  return invoke<CanvasView>("ideation_canvas_load", { root });
}

export function saveCanvas(root: string, text: string, expected: string | null): Promise<CanvasView> {
  return invoke<CanvasView>("ideation_canvas_save", { root, text, expected });
}

export function addCanvasImage(root: string, source: string): Promise<string> {
  return invoke<string>("ideation_canvas_add_image", { root, source });
}

export function canvasImage(root: string, relative: string): Promise<string> {
  return invoke<string>("ideation_canvas_image", { root, relative });
}
