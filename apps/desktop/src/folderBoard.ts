import { invoke } from "@tauri-apps/api/core";
import type { BoardColumn } from "./generated/BoardColumn";
import type { BoardView } from "./generated/BoardView";
import { translate, type Locale } from "./i18n";

export function getFolderBoard(root: string): Promise<BoardView> {
  return invoke<BoardView>("folder_board_view", { path: root });
}

export function columnLabel(locale: Locale, column: BoardColumn): string {
  return column.name_key ? translate(locale, column.name_key) : column.status;
}
