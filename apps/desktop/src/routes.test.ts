import { describe, expect, it } from "vitest";
import { ideationRoute, parseRoute, partRoute, projectHomeRoute } from "./routes";

describe("routes", () => {
  it("builds and parses section page routes with optional designId", () => {
    const path = partRoute("prj 1", "prt_1", "dsn_1");
    expect(path).toBe("/p/prj%201/part/prt_1?designId=dsn_1");
    expect(parseRoute("/p/prj%201/part/prt_1", "?designId=dsn_1")).toEqual({
      kind: "part",
      projectId: "prj 1",
      partId: "prt_1",
      designId: "dsn_1",
    });
    expect(parseRoute("/p/p1/part/prt_1")).toEqual({
      kind: "part",
      projectId: "p1",
      partId: "prt_1",
      designId: undefined,
    });
  });

  it("builds and parses ideation and project home routes", () => {
    expect(ideationRoute("p1", "d1")).toBe("/p/p1/d/d1/ideation");
    expect(parseRoute(ideationRoute("p1", "d1"))).toEqual({
      kind: "ideation",
      projectId: "p1",
      designId: "d1",
    });
    expect(parseRoute(projectHomeRoute("p1"))).toEqual({
      kind: "project",
      projectId: "p1",
    });
    expect(parseRoute("/")).toEqual({ kind: "home" });
  });
});
