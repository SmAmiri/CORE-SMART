/**
 * Minimal route parser/builder for the two deep-linkable pages of this
 * branch: design ideation and the section page. The app shell keeps its
 * existing in-memory screen state; these helpers only mirror routes in the
 * browser history for the pages that have a path in the contract.
 */

export type AppRoute =
  | { kind: "home" }
  | { kind: "project"; projectId: string }
  | { kind: "part"; projectId: string; partId: string; designId?: string }
  | { kind: "ideation"; projectId: string; designId: string };

function decode(segment: string): string {
  try {
    return decodeURIComponent(segment);
  } catch {
    return segment;
  }
}

export function parseRoute(pathname: string, search = ""): AppRoute {
  const segments = pathname
    .split("/")
    .filter((segment) => segment.length > 0)
    .map(decode);
  if (segments[0] !== "p" || !segments[1]) return { kind: "home" };
  const projectId = segments[1];
  if (segments[2] === "part" && segments[3]) {
    const designId =
      new URLSearchParams(search).get("designId") ||
      new URLSearchParams(search).get("design") ||
      undefined;
    return { kind: "part", projectId, partId: segments[3], designId };
  }
  if (segments[2] === "d" && segments[3] && segments[4] === "ideation") {
    return { kind: "ideation", projectId, designId: segments[3] };
  }
  return { kind: "project", projectId };
}

export function projectHomeRoute(projectId: string): string {
  return `/p/${encodeURIComponent(projectId)}`;
}

export function partRoute(
  projectId: string,
  partId: string,
  designId?: string
): string {
  const base = `/p/${encodeURIComponent(projectId)}/part/${encodeURIComponent(partId)}`;
  return designId
    ? `${base}?designId=${encodeURIComponent(designId)}`
    : base;
}

export function ideationRoute(projectId: string, designId: string): string {
  return `/p/${encodeURIComponent(projectId)}/d/${encodeURIComponent(designId)}/ideation`;
}
