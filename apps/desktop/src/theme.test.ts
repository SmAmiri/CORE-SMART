import { describe, expect, it } from "vitest";
import {
  THEME_STORAGE_KEY,
  applyTheme,
  parseTheme,
  readSavedTheme,
  resolveTheme,
  saveTheme,
  systemTheme,
} from "./theme";

describe("theme choice", () => {
  it("accepts only the two known values", () => {
    expect(parseTheme("light")).toBe("light");
    expect(parseTheme("dark")).toBe("dark");
    expect(parseTheme("system")).toBeNull();
    expect(parseTheme("DARK")).toBeNull();
    expect(parseTheme("")).toBeNull();
    expect(parseTheme(null)).toBeNull();
  });

  it("reads the OS preference as one of the two themes", () => {
    expect(systemTheme(true)).toBe("dark");
    expect(systemTheme(false)).toBe("light");
  });

  it("starts from the OS preference unless an explicit choice was saved", () => {
    // The default is the system default: two explicit themes, one OS default.
    expect(resolveTheme(null, "dark")).toBe("dark");
    expect(resolveTheme(null, "light")).toBe("light");
    expect(resolveTheme("light", "dark")).toBe("light");
    expect(resolveTheme("dark", "light")).toBe("dark");
  });

  it("reads a saved choice and ignores unknown or blocked storage", () => {
    expect(
      readSavedTheme({ getItem: (key) => (key === THEME_STORAGE_KEY ? "dark" : null) })
    ).toBe("dark");
    expect(readSavedTheme({ getItem: () => "sepia" })).toBeNull();
    expect(
      readSavedTheme({
        getItem: () => {
          throw new Error("storage blocked");
        },
      })
    ).toBeNull();
    expect(readSavedTheme(null)).toBeNull();
  });

  it("paints the chosen theme on the document root and clears it for the OS", () => {
    const root = { dataset: {} as Record<string, string> };
    applyTheme("dark", root as unknown as HTMLElement);
    expect(root.dataset.theme).toBe("dark");
    applyTheme("light", root as unknown as HTMLElement);
    expect(root.dataset.theme).toBe("light");
    applyTheme(null, root as unknown as HTMLElement);
    expect("theme" in root.dataset).toBe(false);
    expect(() => applyTheme("dark", null)).not.toThrow();
  });

  it("saves the explicit choice for the next run", () => {
    const written: Array<[string, string]> = [];
    saveTheme(
      {
        setItem: (key: string, value: string) => {
          written.push([key, value]);
        },
      },
      "light"
    );
    expect(written).toEqual([[THEME_STORAGE_KEY, "light"]]);
    expect(() =>
      saveTheme(
        {
          setItem: () => {
            throw new Error("storage full");
          },
        },
        "dark"
      )
    ).not.toThrow();
    expect(() => saveTheme(null, "dark")).not.toThrow();
  });
});
