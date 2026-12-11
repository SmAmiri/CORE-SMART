import { describe, expect, it } from "vitest";

import {
  addBranch,
  addGroup,
  addText,
  bounds,
  connect,
  emptyCanvas,
  freeSpot,
  membersOf,
  moveNode,
  parseCanvas,
  removeNode,
  serializeCanvas,
  setRole,
  suggestions,
  world,
} from "./ideationCanvas";

// Sample themes from the G&G^SMART brief, used only to exercise the board.
const THEMES = ["زندگی مدرن در پیوند با طبیعت", "فضای سبز", "فناوری هوشمند", "آرامش و کاهش استرس"];

describe("ideation canvas", () => {
  it("starts empty and requires nothing", () => {
    const canvas = emptyCanvas();
    const items = suggestions(canvas);
    expect(items.map((item) => item.id)).toEqual([
      "main-idea", "vision", "scope", "idea", "question", "group", "connect", "image", "ai",
    ]);
    expect(items.find((item) => item.id === "connect")?.available).toBe(false);
    expect(items.find((item) => item.id === "ai")?.available).toBe(false);
    expect(items.filter((item) => item.id !== "connect" && item.id !== "ai").every((item) => item.available)).toBe(true);
  });

  it("adds free cards without overlapping", () => {
    let canvas = emptyCanvas();
    for (const text of THEMES) canvas = addText(canvas, text).canvas;
    expect(canvas.nodes).toHaveLength(4);
    expect(canvas.nodes.every((node) => node.coresmartRole === undefined)).toBe(true);
    for (let i = 0; i < canvas.nodes.length; i += 1) {
      for (let j = i + 1; j < canvas.nodes.length; j += 1) {
        const a = canvas.nodes[i];
        const b = canvas.nodes[j];
        const overlap = a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
        expect(overlap).toBe(false);
      }
    }
  });

  it("roles are optional labels that can be removed again", () => {
    const added = addText(emptyCanvas(), THEMES[0], { role: "main-idea" });
    expect(suggestions(added.canvas)[0]).toMatchObject({ id: "main-idea", count: 1, focus: added.id });
    const freed = setRole(added.canvas, added.id, null);
    expect(freed.nodes[0].coresmartRole).toBeUndefined();
    expect(freed.nodes[0].color).toBeUndefined();
  });

  it("branches connect to their source and removing a card removes its links", () => {
    const root = addText(emptyCanvas(), THEMES[0]);
    const a = addBranch(root.canvas, root.id, THEMES[1]);
    const b = addBranch(a.canvas, root.id, THEMES[2]);
    expect(b.canvas.edges).toHaveLength(2);
    expect(b.canvas.edges.every((edge) => edge.fromNode === root.id)).toBe(true);
    const removed = removeNode(b.canvas, root.id);
    expect(removed.edges).toHaveLength(0);
    expect(removed.nodes).toHaveLength(2);
  });

  it("does not duplicate or self-link connections", () => {
    let canvas = addText(emptyCanvas(), "a", { id: "a" }).canvas;
    canvas = addText(canvas, "b", { id: "b" }).canvas;
    canvas = connect(canvas, "a", "b");
    canvas = connect(canvas, "b", "a");
    canvas = connect(canvas, "a", "a");
    expect(canvas.edges).toHaveLength(1);
  });

  it("a group carries the cards inside it", () => {
    let canvas = addGroup(emptyCanvas(), "طبیعت", "g").canvas;
    canvas = addText(canvas, THEMES[1], { id: "in", at: { x: 40, y: 60 } }).canvas;
    canvas = addText(canvas, THEMES[2], { id: "out", at: { x: 2000, y: 2000 } }).canvas;
    expect(membersOf(canvas, "g")).toEqual(["in"]);
    const moved = moveNode(canvas, "g", 100, 50);
    expect(moved.nodes.find((node) => node.id === "in")).toMatchObject({ x: 140, y: 110 });
    expect(moved.nodes.find((node) => node.id === "out")).toMatchObject({ x: 2000, y: 2000 });
  });

  it("the board grows with its content", () => {
    const small = world(emptyCanvas());
    let canvas = addText(emptyCanvas(), "far", { at: { x: 3000, y: 2500 } }).canvas;
    canvas = addText(canvas, "near", { at: { x: -900, y: -400 } }).canvas;
    const big = world(canvas);
    expect(big.width).toBeGreaterThan(small.width);
    expect(big.height).toBeGreaterThan(small.height);
    expect(big.originX).toBeLessThanOrEqual(bounds(canvas).minX);
  });

  it("keeps unknown JSON Canvas fields through parse and serialize", () => {
    const text = JSON.stringify({
      nodes: [{ id: "a", type: "text", x: 0, y: 0, width: 10, height: 10, text: "t", styleAttributes: { shape: "pill" } }],
      edges: [],
      metadata: { version: "1.0" },
    });
    const back = JSON.parse(serializeCanvas(parseCanvas(text)));
    expect(back.metadata.version).toBe("1.0");
    expect(back.nodes[0].styleAttributes.shape).toBe("pill");
    expect(parseCanvas("")).toEqual(emptyCanvas());
  });

  it("finds a free spot next to a requested point", () => {
    const canvas = addText(emptyCanvas(), "x", { at: { x: 0, y: 0 } }).canvas;
    const spot = freeSpot(canvas, { x: 0, y: 0 });
    expect(spot).not.toEqual({ x: 0, y: 0 });
  });
});
