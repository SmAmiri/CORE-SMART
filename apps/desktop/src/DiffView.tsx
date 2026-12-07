import { diffLines } from "./diff";

/**
 * A before/after preview. The block is laid out left-to-right because it is
 * file content, so the +/- column stays stable; every line's own text is
 * isolated so Persian lines keep their own direction.
 */
export function DiffView({
  before,
  after,
  live = false,
}: {
  before: string;
  after: string;
  live?: boolean;
}) {
  return (
    <div className="diff" dir="ltr" aria-live={live ? "polite" : undefined}>
      {diffLines(before, after).map((line, index) => (
        <p key={index} className={"diff-" + line.kind}>
          <span className="diff-marker" aria-hidden="true">
            {line.kind === "added" ? "+" : line.kind === "removed" ? "-" : " "}
          </span>
          <bdi dir="auto">{line.text}</bdi>
        </p>
      ))}
    </div>
  );
}
