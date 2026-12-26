import { EngineClient, EngineError, expectKind, type WorkerLike } from "./client";
import type { FromWorker, ToWorker } from "./messages";
import type { Request } from "./protocol/Request";

class FakeWorker implements WorkerLike {
  onmessage: ((ev: MessageEvent<FromWorker>) => void) | null = null;
  onerror: ((ev: ErrorEvent) => void) | null = null;
  sent: ToWorker[] = [];
  postMessage(m: ToWorker) {
    this.sent.push(m);
  }
  terminate() {}
  emit(m: FromWorker) {
    this.onmessage?.({ data: m } as MessageEvent<FromWorker>);
  }
}

describe("EngineClient", () => {
  it("a worker that stops fails what is waiting and what comes after, instead of hanging", async () => {
    const w = new FakeWorker();
    const c = new EngineClient(w);
    w.emit({ type: "ready", saveFormat: 1 });
    const p = c.request({ kind: "query", payload: { type: "overview" } });
    w.onerror?.({ message: "out of memory" } as ErrorEvent);
    await expect(p).rejects.toThrow("out of memory");
    expect(c.failed).toBe(true);
    await expect(c.request({ kind: "query", payload: { type: "overview" } })).rejects.toThrow("out of memory");
  });

  it("correlates responses by request id", async () => {
    const w = new FakeWorker();
    const c = new EngineClient(w);
    w.emit({ type: "ready", saveFormat: 1 });
    await c.ready;
    const p1 = c.request({ kind: "query", payload: { type: "overview" } });
    const p2 = c.request({ kind: "query", payload: { type: "diagnostics" } });
    const [r1, r2] = w.sent.map((m) => (m.type === "request" ? (JSON.parse(m.json) as Request) : null));
    w.emit({ type: "response", json: JSON.stringify({ request_id: r2?.request_id, result: { status: "err", error: { code: "no_game", message: "none" } } }) });
    w.emit({ type: "response", json: JSON.stringify({ request_id: r1?.request_id, result: { status: "ok", body: { kind: "locale", payload: { lang: "en", ftl: "" } } } }) });
    expect(expectKind(await p1, "locale").lang).toBe("en");
    await expect(p2).rejects.toBeInstanceOf(EngineError);
  });

  it("is quiet only when nothing but idle work has been asked for a while", async () => {
    vi.useFakeTimers();
    try {
      const w = new FakeWorker();
      const c = new EngineClient(w);
      vi.advanceTimersByTime(1000);
      expect(c.quietFor(800)).toBe(true);
      // Idle work does not count.
      void c.request({ kind: "query", payload: { type: "idle_work" } });
      expect(c.quietFor(800)).toBe(true);
      // The player's request does, while open and for a while after its answer.
      const p = c.request({ kind: "query", payload: { type: "overview" } });
      const sent = w.sent.at(-1);
      const id = sent?.type === "request" ? (JSON.parse(sent.json) as Request).request_id : 0;
      vi.advanceTimersByTime(2000);
      expect(c.quietFor(800)).toBe(false);
      w.emit({ type: "response", json: JSON.stringify({ request_id: id, result: { status: "ok", body: { kind: "locale", payload: { lang: "en", ftl: "" } } } }) });
      await p;
      expect(c.quietFor(800)).toBe(false);
      vi.advanceTimersByTime(800);
      expect(c.quietFor(800)).toBe(true);
    } finally {
      vi.useRealTimers();
    }
  });

  it("rejects pending requests on a fatal worker error", async () => {
    const w = new FakeWorker();
    const c = new EngineClient(w);
    const p = c.request({ kind: "query", payload: { type: "overview" } });
    w.emit({ type: "fatal", message: "boom" });
    await expect(p).rejects.toThrow("boom");
    await expect(c.ready).rejects.toThrow("boom");
  });
});
