// Main thread ⇄ worker envelope. The protocol payloads themselves are the
// generated Rust DTOs in ./protocol (DEC-043).
import type { SaveRequestDto } from "./protocol/SaveRequestDto";

export type ToWorker =
  | { type: "request"; json: string }
  | { type: "export_save"; id: number; request: SaveRequestDto }
  | { type: "import_save"; id: number; bytes: Uint8Array }
  | { type: "read_save_meta"; id: number; bytes: Uint8Array }
  | { type: "read_save_summary"; id: number; bytes: Uint8Array }
  /** The engine's part of a bug report (`ReportCore` JSON). */
  | { type: "report_core"; id: number };

export type FromWorker =
  /** `saveFormat`: the one save format this build reads (`SAVE_FORMAT_VERSION`). */
  | { type: "ready"; saveFormat: number }
  | { type: "progress"; stage: string; fraction: number }
  | { type: "fatal"; message: string }
  | { type: "response"; json: string }
  | { type: "save_bytes"; id: number; bytes: Uint8Array }
  | { type: "import_result"; id: number; json: string }
  | { type: "meta_result"; id: number; json: string }
  | { type: "summary_result"; id: number; json: string }
  | { type: "report_core_result"; id: number; json: string }
  | { type: "op_error"; id: number; message: string };
