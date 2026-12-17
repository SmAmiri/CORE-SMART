/**
 * Geometry of the project home graph (ADR-0034): the 1200×680 canvas, the
 * five bud slots of the mockup, the tendrils to the core and the scale that
 * fits a window without horizontal scrolling.
 */

export const GRAPH_WIDTH = 1200;
export const GRAPH_HEIGHT = 680;
export const CORE: [number, number] = [600, 340];
export const CORE_RADIUS = 270;

/** Slots of the five buds around the core, in the mockup's order. */
export const SLOTS: [number, number][] = [
  [980, 150],
  [980, 530],
  [220, 340],
  [250, 590],
  [250, 90],
];

/**
 * The point where the line from the core centre towards `(x, y)` leaves the
 * core circle: the tendril starts at the edge, never under the core.
 */
function onCoreEdge(x: number, y: number): [number, number] {
  const dx = x - CORE[0];
  const dy = y - CORE[1];
  const len = Math.hypot(dx, dy) || 1;
  return [CORE[0] + (dx / len) * CORE_RADIUS, CORE[1] + (dy / len) * CORE_RADIUS];
}

/**
 * The mockup's hand-drawn control points, keyed by the bud slot they end at
 * (never by index, so a reordered SLOTS keeps each curve on its own slot).
 */
const MOCKUP_CONTROLS: Record<string, [[number, number], [number, number]]> = {
  "980,150": [[890, 170], [930, 190]],
  "980,530": [[890, 510], [930, 490]],
  "220,340": [[300, 320], [270, 360]],
  "250,590": [[330, 540], [310, 570]],
  "250,90": [[330, 140], [310, 110]],
};

/** One wavy tendril from the core edge to a bud slot, as in the mockup. */
export function tendril(slot: number): string {
  const [x, y] = SLOTS[slot];
  const [sx, sy] = onCoreEdge(x, y);
  let first: [number, number];
  let second: [number, number];
  const mockup = MOCKUP_CONTROLS[`${x},${y}`];
  if (mockup) {
    [first, second] = mockup;
  } else {
    // A slot the mockup does not draw: a gentle S along the chord, one
    // control on each side, so the curve never overshoots its endpoints.
    const dx = x - sx;
    const dy = y - sy;
    const len = Math.hypot(dx, dy) || 1;
    const nx = -dy / len;
    const ny = dx / len;
    const offset = 18;
    first = [sx + dx * 0.42 + nx * offset, sy + dy * 0.42 + ny * offset];
    second = [sx + dx * 0.6 - nx * offset, sy + dy * 0.6 - ny * offset];
  }
  return `M${sx.toFixed(1)} ${sy.toFixed(1)} C${first[0].toFixed(1)} ${first[1].toFixed(1)} ${second[0].toFixed(1)} ${second[1].toFixed(1)} ${x} ${y}`;
}

/**
 * Where one bud sits for its index: the next free slot of the mockup. More
 * than five plans keep distinct places by pushing the next ring outward from
 * the core along the same direction, so buds never overlap.
 */
export function slotFor(index: number): { left: number; top: number } {
  const [x, y] = SLOTS[index % SLOTS.length];
  const ring = Math.floor(index / SLOTS.length);
  if (ring === 0) return { left: x, top: y };
  const dx = x - CORE[0];
  const dy = y - CORE[1];
  const len = Math.hypot(dx, dy) || 1;
  const push = ring * 96;
  return { left: x + (dx / len) * push, top: y + (dy / len) * push };
}

/** The canvas shrinks to the window width; it never grows past its size. */
export function canvasScale(width: number): number {
  return Math.min(1, Math.max(0.2, width / GRAPH_WIDTH));
}
