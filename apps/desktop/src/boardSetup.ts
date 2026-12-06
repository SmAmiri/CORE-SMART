import { invoke } from "@tauri-apps/api/core";
import type { BoardProfileMapping } from "./generated/BoardProfileMapping";
import type { OnboardReport } from "./generated/OnboardReport";
import type { ProfileSetupView } from "./generated/ProfileSetupView";

export function boardSetupScan(root: string): Promise<OnboardReport> {
  return invoke<OnboardReport>("board_setup_scan", { root });
}

export function boardSetupSave(
  root: string,
  mapping: BoardProfileMapping
): Promise<ProfileSetupView> {
  return invoke<ProfileSetupView>("board_setup_save", { root, mapping });
}

/** Stable key for a candidate: relative file plus table number. */
export function candidateSetupKey(relative: string, ordinal: number): string {
  return `${relative}:${ordinal}`;
}
