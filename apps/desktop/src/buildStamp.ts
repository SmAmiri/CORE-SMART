// The build stamp the shipped bundle carries. The three values are replaced by
// vite at build time (see vite.config.ts and build-stamp.mjs); in a test run
// they are replaced by the vitest define block below, and outside a bundler
// they fall back to "unknown" instead of throwing.
//
// This is deliberately independent of whether a project is open: the stamp is
// about the binary, not about the workspace.

declare const __CORESMART_BUILD_COMMIT__: string | undefined;
declare const __CORESMART_BUILD_DIRTY__: boolean | undefined;
declare const __CORESMART_BUILD_TIME__: string | undefined;

export type BuildStamp = {
  /** Short commit hash, or "unknown" when the build had no git state. */
  commit: string;
  /** True when the working tree had uncommitted changes at build time. */
  dirty: boolean;
  /** Build time, ISO 8601 in UTC to the second. */
  builtAt: string;
  /** The exact string shown in the UI: `<commit>[-dirty] <builtAt>`. */
  text: string;
};

function read(name: "commit" | "dirty" | "time"): string | boolean | undefined {
  if (name === "commit") {
    return typeof __CORESMART_BUILD_COMMIT__ === "undefined" ? undefined : __CORESMART_BUILD_COMMIT__;
  }
  if (name === "dirty") {
    return typeof __CORESMART_BUILD_DIRTY__ === "undefined" ? undefined : __CORESMART_BUILD_DIRTY__;
  }
  return typeof __CORESMART_BUILD_TIME__ === "undefined" ? undefined : __CORESMART_BUILD_TIME__;
}

/** Joins the parts into the one string the UI shows. Exported for its test. */
export function formatBuildStamp({
  commit,
  dirty,
  builtAt,
}: {
  commit: string;
  dirty: boolean;
  builtAt: string;
}): string {
  const hash = dirty ? `${commit}-dirty` : commit;
  return builtAt ? `${hash} ${builtAt}` : hash;
}

export const BUILD_STAMP: BuildStamp = (() => {
  const commit = read("commit");
  const dirty = read("dirty");
  const builtAt = read("time");
  const resolved = {
    commit: typeof commit === "string" && commit ? commit : "unknown",
    dirty: dirty === true,
    builtAt: typeof builtAt === "string" ? builtAt : "",
  };
  return { ...resolved, text: formatBuildStamp(resolved) };
})();
