/**
 * Pure tree-canvas layout for the design ideation page.
 * Mirrors docs/design/planidea-page/index.html `stage()` exactly:
 * five part nodes per row, canvas height grows with each row.
 */

export const STAGE_WIDTH = 860;
export const PARTS_PER_ROW = 5;

export const CORE_POINT = { left: 430, top: 170 } as const;
export const CAPABILITIES_POINT = { left: 150, top: 50 } as const;
export const FORM_POINT = { left: 710, top: 50 } as const;

export interface StagePoint {
  left: number;
  top: number;
}

export interface TreeLayout {
  rows: number;
  height: number;
  parts: StagePoint[];
}

export function partPoint(
  index: number,
  total: number
): StagePoint {
  const row = Math.floor(index / PARTS_PER_ROW);
  const inRow = Math.min(PARTS_PER_ROW, total - row * PARTS_PER_ROW);
  const position = index % PARTS_PER_ROW;
  const left =
    inRow === 1 ? 430 : 100 + (position * 660) / (inRow - 1);
  const top =
    300 +
    row * 90 +
    (inRow > 1 ? 30 * Math.sin((Math.PI * position) / (inRow - 1)) : 0);
  return { left, top };
}

export function treeLayout(partCount: number): TreeLayout {
  const count = Math.max(0, Math.trunc(partCount));
  const rows = Math.max(1, Math.ceil(count / PARTS_PER_ROW));
  const height = 330 + rows * 90;
  const parts: StagePoint[] = [];
  for (let index = 0; index < count; index += 1) {
    parts.push(partPoint(index, count));
  }
  return { rows, height, parts };
}

/** Curved tree edge between two points (mockup `L`). */
export function treeEdge(from: StagePoint, to: StagePoint): string {
  const midX = (from.left + to.left) / 2;
  const midY = (from.top + to.top) / 2 - 20;
  return `M${from.left} ${from.top} Q${midX} ${midY} ${to.left} ${to.top}`;
}
