import { describe, expect, it } from "vitest";
import { newPrefixedId, newUlid } from "./ids";

const CROCKFORD = /^[0-9A-HJKMNP-TV-Z]{26}$/;

describe("prefixed ULID ids", () => {
  it("generates canonical 26-character Crockford ULIDs", () => {
    const first = newUlid();
    const second = newUlid();
    expect(first).toMatch(CROCKFORD);
    expect(second).toMatch(CROCKFORD);
    expect(second).not.toBe(first);
    expect(second > first).toBe(true);
  });

  it("adds the kind prefix for every id kind", () => {
    expect(newPrefixedId("dsn")).toMatch(/^dsn_[0-9A-HJKMNP-TV-Z]{26}$/);
    expect(newPrefixedId("cap")).toMatch(/^cap_[0-9A-HJKMNP-TV-Z]{26}$/);
    expect(newPrefixedId("var")).toMatch(/^var_[0-9A-HJKMNP-TV-Z]{26}$/);
    expect(newPrefixedId("prt")).toMatch(/^prt_[0-9A-HJKMNP-TV-Z]{26}$/);
    expect(newPrefixedId("itm")).toMatch(/^itm_[0-9A-HJKMNP-TV-Z]{26}$/);
  });
});
