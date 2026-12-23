// Storage abstraction (DEC-052, TECH-009). The game talks only to SaveStore;
// IndexedDB is the MVP implementation and cloud providers plug in later.
import type { RunModeDto } from "../engine/protocol/RunModeDto";
import type { SaveMetaDto } from "../engine/protocol/SaveMetaDto";

export type RunStatus = "active" | "ended" | "diverged";

export interface RunRecord {
  runId: string;
  mode: RunModeDto;
  status: RunStatus;
  revision: number;
  meta: SaveMetaDto;
  bytes: Uint8Array;
  updatedAt: string;
  /** The player's town, for the saved-runs list and export file names. */
  name?: string | undefined;
  /**
   * Whose run it is, for the title screen's list: the player's name, the Fluent key of their post's
   * title and their home place (the pocket header's words). Written each time the game saves; runs
   * saved before have none until the title screen reads it from the save once.
   */
  player?: RunPlayer | undefined;
  /** Fluent key of the run's storyteller (DEC-033), for the saved-runs list. */
  storyteller?: string | undefined;
}

export interface RunPlayer {
  name: string;
  roleKey: string;
  home: string;
}

export type RunSummary = Omit<RunRecord, "bytes">;

/** The stored run is not the one this writer is continuing: another tab has saved it since. */
export class SaveConflictError extends Error {
  constructor(runId: string, stored: number, onto: number) {
    super(`run ${runId} is stored at revision ${stored}, not ${onto}`);
    this.name = "SaveConflictError";
  }
}

export interface SaveStore {
  listRuns(): Promise<RunSummary[]>;
  getRun(runId: string): Promise<RunRecord | undefined>;
  /**
   * Store a run. `onto`: the revision the writer last saw stored; when the stored run has moved on from it
   * (another tab played it), nothing is written and the promise rejects with a `SaveConflictError`. Without it
   * the record replaces whatever is there.
   */
  putRun(record: RunRecord, onto?: number): Promise<void>;
  deleteRun(runId: string): Promise<void>;
  /** Story-mode chapter checkpoints (DEC-008). */
  putCheckpoint(runId: string, revision: number, bytes: Uint8Array): Promise<void>;
  listCheckpoints(runId: string): Promise<number[]>;
  getSetting<T>(key: string): Promise<T | undefined>;
  putSetting<T>(key: string, value: T): Promise<void>;
}

/** Random hex identifier with `bytes` bytes of entropy. */
export function randomHex(bytes = 16): string {
  const a = new Uint8Array(bytes);
  crypto.getRandomValues(a);
  return Array.from(a, (b) => b.toString(16).padStart(2, "0")).join("");
}

/** Stable per-device identifier for sync lineage. */
export async function deviceId(store: SaveStore): Promise<string> {
  const existing = await store.getSetting<string>("device_id");
  if (existing) return existing;
  const id = randomHex(8);
  await store.putSetting("device_id", id);
  return id;
}
