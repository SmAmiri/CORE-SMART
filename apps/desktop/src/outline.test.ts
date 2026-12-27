import { describe, expect, it } from "vitest";
import { nextUntitledPlanTitle } from "./outline";

describe("nextUntitledPlanTitle", () => {
  it("returns the base title when no plan has it yet", () => {
    expect(nextUntitledPlanTitle("طرح بی‌نام", [], "fa")).toBe("طرح بی‌نام");
    expect(
      nextUntitledPlanTitle("Untitled plan", [{ title: "Another plan" }], "en")
    ).toBe("Untitled plan");
  });

  it("numbers repeated untitled plans in the current locale", () => {
    const plans = [
      { title: "طرح بی‌نام" },
      { title: "طرح بی‌نام ۲" },
    ];
    expect(nextUntitledPlanTitle("طرح بی‌نام", plans, "fa")).toBe(
      "طرح بی‌نام ۳"
    );
    expect(
      nextUntitledPlanTitle(
        "Untitled plan",
        [{ title: "Untitled plan" }, { title: "untitled plan 2" }],
        "en"
      )
    ).toBe("Untitled plan 3");
  });
});
