import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import { getAppInfo } from "./ipc";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("typed IPC wrapper", () => {
  it("calls the app_info command and returns its typed result", async () => {
    const expected = {
      name: "CORE-SMART",
      version: "0.1.0",
      default_locale: "fa",
      data_dir_name: "CORE-SMART Data",
    };
    vi.mocked(invoke).mockResolvedValue(expected);

    await expect(getAppInfo()).resolves.toEqual(expected);
    expect(invoke).toHaveBeenCalledWith("app_info");
  });
});
