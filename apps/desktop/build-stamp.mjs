// Build stamp: the short commit hash and the build time, baked into the bundle
// by vite.config.ts at build time. Nothing here runs at runtime; the value is
// substituted into the shipped JavaScript as a string literal.
//
// Plain .mjs on purpose: vite.config.ts is type-checked by `npm run typecheck`
// and the desktop package ships no Node type definitions, so the git call lives
// outside the type-checked tree and is described by build-stamp.d.mts.

import { execFileSync } from "node:child_process";

/** Reads the commit and working-tree state of the repository at `cwd`. */
export function readGitState(cwd) {
  try {
    const commit = execFileSync("git", ["rev-parse", "--short=7", "HEAD"], {
      cwd,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    const status = execFileSync("git", ["status", "--porcelain"], {
      cwd,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    });
    return { commit: commit || "unknown", dirty: status.trim().length > 0 };
  } catch {
    // Not a repository, or git is unavailable: the app still builds and still
    // carries a stamp, it just cannot name a commit.
    return { commit: "unknown", dirty: false };
  }
}

/**
 * The canonical stamp string: `<commit>` or `<commit>-dirty`, then the build
 * time in UTC to the second. Two builds from the same clean commit produce the
 * same hash part and a different time part.
 */
export function formatBuildStamp({ commit, dirty, builtAt }) {
  return `${dirty ? `${commit}-dirty` : commit} ${builtAt}`;
}

/** ISO 8601 in UTC, seconds precision, so the string is stable and sortable. */
export function formatBuildTime(date) {
  return date.toISOString().replace(/\.\d{3}Z$/, "Z");
}

/**
 * Builds the stamp. `git` and `now` are injectable so the tests are
 * deterministic; the build passes neither.
 */
export function computeBuildStamp({ cwd = process.cwd(), now = new Date(), git = readGitState } = {}) {
  const state = git(cwd);
  const builtAt = formatBuildTime(now);
  return {
    commit: state.commit,
    dirty: state.dirty,
    builtAt,
    text: formatBuildStamp({ commit: state.commit, dirty: state.dirty, builtAt }),
  };
}

/**
 * The stamp for the package this file lives in. vite.config.ts calls this
 * rather than resolving its own directory, so the type-checked config never
 * touches `import.meta.dirname` (the desktop package has no Node types).
 */
export function computeBuildStampHere({ now = new Date(), git = readGitState } = {}) {
  return computeBuildStamp({ cwd: import.meta.dirname, now, git });
}
