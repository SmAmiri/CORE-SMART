import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { BuildStamp } from "./BuildStamp";
import { BUILD_STAMP, formatBuildStamp } from "./buildStamp";
// The build-time helper is plain JavaScript with a declaration file beside it.
import {
  computeBuildStamp,
  formatBuildStamp as formatFromGit,
  formatBuildTime,
} from "../build-stamp.mjs";

describe("build stamp string", () => {
  it("is the short commit, a -dirty suffix when the tree is dirty, then the build time", () => {
    expect(
      formatBuildStamp({ commit: "3f2cb3d", dirty: false, builtAt: "2026-12-08T07:15:00Z" })
    ).toBe("3f2cb3d 2026-12-08T07:15:00Z");
    expect(
      formatBuildStamp({ commit: "3f2cb3d", dirty: true, builtAt: "2026-12-08T07:15:00Z" })
    ).toBe("3f2cb3d-dirty 2026-12-08T07:15:00Z");
  });

  it("keeps the hash stable across rebuilds of the same clean commit", () => {
    const first = computeBuildStamp({
      git: () => ({ commit: "3f2cb3d", dirty: false }),
      now: new Date("2026-12-08T07:15:00Z"),
    });
    const second = computeBuildStamp({
      git: () => ({ commit: "3f2cb3d", dirty: false }),
      now: new Date("2026-12-08T09:40:12Z"),
    });
    expect(first.commit).toBe(second.commit);
    expect(first.text.split(" ")[0]).toBe(second.text.split(" ")[0]);
    // The time part is allowed to differ; that is the point of recording it.
    expect(first.builtAt).not.toBe(second.builtAt);
  });

  it("marks a dirty working tree and drops the marker again on a clean one", () => {
    const dirty = computeBuildStamp({
      git: () => ({ commit: "3f2cb3d", dirty: true }),
      now: new Date("2026-12-08T07:15:00Z"),
    });
    expect(dirty.text).toBe("3f2cb3d-dirty 2026-12-08T07:15:00Z");
    const clean = computeBuildStamp({
      git: () => ({ commit: "3f2cb3d", dirty: false }),
      now: new Date("2026-12-08T07:15:00Z"),
    });
    expect(clean.text).toBe("3f2cb3d 2026-12-08T07:15:00Z");
  });

  it("formats the build time in UTC to the second", () => {
    expect(formatBuildTime(new Date("2026-12-08T07:15:00.123Z"))).toBe("2026-12-08T07:15:00Z");
    expect(formatFromGit({ commit: "abc1234", dirty: false, builtAt: "2026-12-08T07:15:00Z" })).toBe(
      "abc1234 2026-12-08T07:15:00Z"
    );
  });

  it("still produces a stamp when the build had no git state", () => {
    const stamp = computeBuildStamp({
      git: () => ({ commit: "unknown", dirty: false }),
      now: new Date("2026-12-08T07:15:00Z"),
    });
    expect(stamp.text).toBe("unknown 2026-12-08T07:15:00Z");
  });
});

describe("the stamp the bundle carries", () => {
  it("is a non-empty commit and time, and its text matches its parts", () => {
    expect(BUILD_STAMP.commit).not.toBe("");
    expect(BUILD_STAMP.text).toBe(
      formatBuildStamp({
        commit: BUILD_STAMP.commit,
        dirty: BUILD_STAMP.dirty,
        builtAt: BUILD_STAMP.builtAt,
      })
    );
  });
});

describe("build stamp on screen", () => {
  const stamp = { commit: "3f2cb3d", dirty: false, builtAt: "2026-12-08T07:15:00Z", text: "3f2cb3d 2026-12-08T07:15:00Z" };

  it("shows the exact stamp in a low-key footer, isolated left to right", () => {
    const html = renderToStaticMarkup(<BuildStamp locale="en" stamp={stamp} />);
    expect(html).toContain('class="build-stamp"');
    expect(html).toContain("3f2cb3d 2026-12-08T07:15:00Z");
    expect(html).toContain('<bdi dir="ltr" class="bidi-value bidi-code"');
  });

  it("renders the same value in Persian and English, with a translated label", () => {
    const en = renderToStaticMarkup(<BuildStamp locale="en" stamp={stamp} />);
    const fa = renderToStaticMarkup(<BuildStamp locale="fa" stamp={stamp} />);
    expect(en).toContain("Build");
    expect(fa).toContain("ساخت");
    // The stamp itself is a technical value: identical in both catalogues.
    expect(en).toContain(stamp.text);
    expect(fa).toContain(stamp.text);
  });

  it("shows the dirty marker when the build came from a dirty tree", () => {
    const dirty = { ...stamp, dirty: true, text: "3f2cb3d-dirty 2026-12-08T07:15:00Z" };
    expect(renderToStaticMarkup(<BuildStamp locale="fa" stamp={dirty} />)).toContain(
      "3f2cb3d-dirty 2026-12-08T07:15:00Z"
    );
  });
});
