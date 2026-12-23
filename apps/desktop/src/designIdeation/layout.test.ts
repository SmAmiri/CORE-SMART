import { describe, expect, it } from "vitest";
import { PARTS_PER_ROW, STAGE_WIDTH, treeEdge, treeLayout } from "./layout";

describe("U6 — tree canvas layout", () => {
  it("keeps one row and the base height for 1 and 5 parts", () => {
    expect(STAGE_WIDTH).toBe(860);
    expect(PARTS_PER_ROW).toBe(5);

    const one = treeLayout(1);
    expect(one.rows).toBe(1);
    expect(one.height).toBe(420);
    expect(one.parts).toEqual([{ left: 430, top: 300 }]);

    const five = treeLayout(5);
    expect(five.rows).toBe(1);
    expect(five.height).toBe(420);
    expect(five.parts).toHaveLength(5);
    expect(five.parts[0]).toEqual({ left: 100, top: 300 });
    expect(five.parts[2]).toEqual({ left: 430, top: 330 });
    expect(five.parts[4]).toEqual({ left: 760, top: 300 });
  });

  it("adds a second row for 6 parts and a third for 11", () => {
    const six = treeLayout(6);
    expect(six.rows).toBe(2);
    expect(six.height).toBe(510);
    expect(six.parts).toHaveLength(6);
    // The lone part of the second row sits under the core.
    expect(six.parts[5].left).toBe(430);
    expect(six.parts[5].top).toBe(390);

    const eleven = treeLayout(11);
    expect(eleven.rows).toBe(3);
    expect(eleven.height).toBe(600);
    expect(eleven.parts).toHaveLength(11);
    expect(eleven.parts[10].left).toBe(430);
    expect(eleven.parts[10].top).toBe(480);
  });

  it("handles an empty design with the base row and height", () => {
    const empty = treeLayout(0);
    expect(empty.rows).toBe(1);
    expect(empty.height).toBe(420);
    expect(empty.parts).toEqual([]);
  });

  it("draws a curved edge between two points", () => {
    expect(treeEdge({ left: 430, top: 170 }, { left: 150, top: 50 })).toBe(
      "M430 170 Q290 90 150 50"
    );
  });
});
