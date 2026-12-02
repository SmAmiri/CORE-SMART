export type DiffLine = {
  kind: "context" | "added" | "removed";
  text: string;
};

export function diffLines(before: string, after: string): DiffLine[] {
  const left = before.split("\n");
  const right = after.split("\n");
  const lengths: number[][] = Array.from({ length: left.length + 1 }, () =>
    Array.from({ length: right.length + 1 }, () => 0)
  );

  for (let row = left.length - 1; row >= 0; row -= 1) {
    for (let column = right.length - 1; column >= 0; column -= 1) {
      lengths[row][column] =
        left[row] === right[column]
          ? lengths[row + 1][column + 1] + 1
          : Math.max(lengths[row + 1][column], lengths[row][column + 1]);
    }
  }

  const lines: DiffLine[] = [];
  let row = 0;
  let column = 0;
  while (row < left.length && column < right.length) {
    if (left[row] === right[column]) {
      lines.push({ kind: "context", text: left[row] });
      row += 1;
      column += 1;
    } else if (lengths[row + 1][column] >= lengths[row][column + 1]) {
      lines.push({ kind: "removed", text: left[row] });
      row += 1;
    } else {
      lines.push({ kind: "added", text: right[column] });
      column += 1;
    }
  }
  while (row < left.length) {
    lines.push({ kind: "removed", text: left[row] });
    row += 1;
  }
  while (column < right.length) {
    lines.push({ kind: "added", text: right[column] });
    column += 1;
  }
  return lines;
}
