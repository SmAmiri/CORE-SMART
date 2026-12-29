// Mirrors `crate::workshop::WorkshopConvertError`
// (apps/desktop/src-tauri/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/**
 * Structured error of `workshop_convert_to_plan` and
 * `workshop_record_conversion`, tagged by `error`.
 */
export type WorkshopConvertError =
  | { error: "other"; message: string }
  | { error: "duplicateName"; name: string }
  | {
      error: "recordConversionFailed";
      code: string;
      plan_id: string;
    };
