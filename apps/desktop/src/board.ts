import { invoke } from "@tauri-apps/api/core";
import type { BoardView } from "./generated/BoardView";
import type { Locale } from "./i18n";

export function getBoard(root: string): Promise<BoardView> {
  return invoke<BoardView>("board_view", { path: root });
}

export function boardStateKey(state: string): string {
  return "board-state-" + state;
}

export function boardDirection(locale: Locale): "ltr" | "rtl" {
  return locale === "fa" ? "rtl" : "ltr";
}

export function boardCount(view: BoardView): number {
  return view.columns.reduce((total, column) => total + column.cards.length, 0);
}

export function boardCardLabel(title: string, status: string): string {
  return title + " - " + status;
}

export function boardDiagnostics(view: BoardView): string[] {
  return view.diagnostics.filter((item, index) => view.diagnostics.indexOf(item) === index);
}
