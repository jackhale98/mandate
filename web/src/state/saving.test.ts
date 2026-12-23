// Saving the running game (audit of 2026-12-23): a save the device refuses
// never stops the game or hides what happened; a tab another tab has played
// past never overwrites the newer save; leaving says what would be lost.
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OverviewView } from "../engine/protocol/OverviewView";
import { SaveConflictError, type RunRecord } from "../persistence/saveStore";
import { useGame } from "./gameStore";
import { useReport } from "./reportStore";

const { putRun, state } = vi.hoisted(() => ({ putRun: vi.fn(), state: { failed: false } }));
vi.mock("../persistence/indexedDbStore", () => ({
  saveStore: () => ({ putRun, listRuns: async () => [], getSetting: async () => "device", putSetting: async () => {} }),
}));
const overview = (turn: number) => ({ turn }) as unknown as OverviewView;
const request = vi.fn(async () => ({ kind: "command_applied", payload: { overview: overview(8), result: null } }));
vi.mock("../engine/client", async (original) => ({
  ...(await original<typeof import("../engine/client")>()),
  engineFailed: () => state.failed,
  engine: () => ({
    request,
    exportSave: async () => new Uint8Array([1]),
    readSaveMeta: async () => ({ saved_at: "2026-12-23T00:00:00Z", revision: 5, run_mode: "ironman" }),
  }),
}));

const full = () => new DOMException("The quota has been exceeded.", "QuotaExceededError");
const act = () => useGame.getState().command({ type: "rest" } as never);
const g = () => useGame.getState();

beforeEach(async () => {
  putRun.mockReset();
  state.failed = false;
  useReport.setState({ errors: [] });
  useGame.setState({ run: { runId: "r", mode: "ironman", revision: 4 }, overview: overview(7), office: null, town: null, screen: "game", busy: false, error: null, saveTrouble: null, refreshDesk: async () => {} });
  // Start from a stored game.
  await g().retrySave();
  useGame.setState({ run: { runId: "r", mode: "ironman", revision: 4 } });
  putRun.mockClear();
});

describe("saving the running game", () => {
  it("writes the next revision onto the one this tab last stored", async () => {
    await act();
    const [record, onto] = putRun.mock.calls[0] as [RunRecord, number];
    expect([record.revision, onto]).toEqual([5, 4]);
    expect(g().run?.revision).toBe(5);
  });

  it("a save that fails still shows what happened, and the next action tries again", async () => {
    putRun.mockRejectedValueOnce(full());
    await act();
    expect(g().overview).toEqual(overview(8));
    expect(g()).toMatchObject({ saveTrouble: "failed", error: null, busy: false });
    expect(g().run?.revision).toBe(4);
    expect(useReport.getState().errors[0]?.message).toContain("quota");
    await act();
    expect(g().saveTrouble).toBeNull();
    expect(g().run?.revision).toBe(5);
  });

  it("a tab another has played past is told so, and writes nothing more", async () => {
    putRun.mockRejectedValue(new SaveConflictError("r", 9, 4));
    await act();
    expect(g().saveTrouble).toBe("elsewhere");
    await g().saveAndQuit();
    expect(g()).toMatchObject({ saveTrouble: "elsewhere", screen: "game" });
    await g().quitUnsaved();
    expect(g()).toMatchObject({ saveTrouble: null, screen: "title", run: null });
  });

  it("quitting with something unsaved asks first; with nothing unsaved it just goes", async () => {
    putRun.mockRejectedValue(full());
    await g().saveAndQuit();
    expect(g().screen).toBe("title");
    useGame.setState({ run: { runId: "r", mode: "ironman", revision: 4 }, screen: "game" });
    await act();
    await g().saveAndQuit();
    expect(g()).toMatchObject({ saveTrouble: "quitting", screen: "game" });
    g().dismissSaveTrouble();
    putRun.mockReset();
    await g().saveAndQuit();
    expect(g().screen).toBe("title");
  });

  it("two saves of one tab follow each other: they are never two tabs", async () => {
    let stored = 4;
    putRun.mockImplementation(async (r: RunRecord, onto: number) => {
      await new Promise((f) => setTimeout(f, 1));
      if (stored !== onto) throw new SaveConflictError("r", stored, onto);
      stored = r.revision;
    });
    await Promise.all([act(), g().setDirective("d", "o"), g().setDirective("d", "o")]);
    expect(g().saveTrouble).toBeNull();
    expect(stored).toBeGreaterThan(4);
  });

  it("a copy can be made while nothing can be stored", async () => {
    putRun.mockRejectedValue(full());
    await act();
    expect((await g().runCopy()).name).toMatch(/\.mandate$/);
  });

  it("a failed engine is an error, not save trouble", async () => {
    state.failed = true;
    putRun.mockRejectedValue(new Error("unreachable"));
    await act();
    expect(g().saveTrouble).toBeNull();
    expect(g().error).toBe("unreachable");
  });
});
