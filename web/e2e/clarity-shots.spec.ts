import { mkdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { devices, expect, test, type Browser, type Page } from "@playwright/test";
import { playTo, startRun } from "./midrun";
import { openPocket, quickMode } from "./pocket";

// Phone screenshots of the clarity pass (playtest of 2026-12-15), on request:
// `CLARITY_SHOTS=<dir>`. The race in Today during a campaign, a debate's
// lines (a record line names what the law did), its result and "Why?". The
// world is exchange.spec.ts's: its rival's debate opens on turn 22.
const SHOTS = process.env.CLARITY_SHOTS;
const SEED = "4243";
const TURN = 22;

// A law of the player's that delivered, in force at the debate: a career
// away in a browser run, so the round is the engine's own view of one
// (src/components/fixtures/exchange/round-record.json, written by
// crates/mandate-wasm/tests/scene_views.rs from this world's debate), put in
// place of the running game's answer once the scene begins.
const roundRecord = readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), "../src/components/fixtures/exchange/round-record.json"), "utf8");

async function swapRound(page: Page) {
  await page.addInitScript((round) => {
    const w = window as unknown as { __swapRound: boolean; Worker: typeof Worker };
    w.__swapRound = false;
    const Base = window.Worker;
    class Swapped extends Base {
      private ids = new Set<number>();
      override postMessage(message: unknown, transfer?: unknown) {
        const m = message as { type?: string; json?: string };
        if (w.__swapRound && m?.type === "request" && typeof m.json === "string") {
          const r = JSON.parse(m.json) as { request_id: number; body: { kind: string; payload?: { type?: string } } };
          if (r.body?.kind === "query" && r.body.payload?.type === "arc_exchange") this.ids.add(r.request_id);
        }
        return (super.postMessage as (m: unknown, t?: unknown) => void)(message, transfer);
      }
      override set onmessage(f: ((ev: MessageEvent) => void) | null) {
        super.onmessage = (ev: MessageEvent) => {
          const m = ev.data as { type?: string; json?: string };
          if (m?.type === "response" && typeof m.json === "string") {
            const res = JSON.parse(m.json) as { request_id: number; result: { status: string; body?: unknown } };
            if (this.ids.has(res.request_id)) {
              res.result = { status: "ok", body: { kind: "arc_exchange", payload: JSON.parse(round) as unknown } };
              f?.(new MessageEvent("message", { data: { ...m, json: JSON.stringify(res) } }));
              return;
            }
          }
          f?.(ev);
        };
      }
      override get onmessage() {
        return super.onmessage;
      }
    }
    w.Worker = Swapped;
  }, roundRecord);
}

async function phone(browser: Browser): Promise<Page> {
  const { defaultBrowserType: _b, ...iphone } = devices["iPhone 13"];
  const ctx = await browser.newContext({ ...iphone, viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, baseURL: test.info().project.use.baseURL });
  return ctx.newPage();
}

test("the race in Today, a debate's lines, its result and Why?", async ({ browser }, info) => {
  test.skip(!SHOTS || info.project.name !== "phone", "screenshots on request, phone only");
  test.setTimeout(600_000);
  mkdirSync(SHOTS ?? ".", { recursive: true });
  const page = await phone(browser);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await quickMode(page);
  await startRun(page, SEED, false);
  await playTo(page, TURN);
  const pocket = await openPocket(page, "today");
  const standing = pocket.getByTestId("race-standing");
  await expect(standing).toBeVisible();
  await standing.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${SHOTS}/race-in-today.png` });
  const row = pocket.locator("[data-need='scene']").first();
  await row.locator(".rw-main").click();
  const scene = page.getByTestId("scene");
  await expect(scene).toBeVisible();
  if ((await scene.getAttribute("data-mode")) === "plain") await scene.getByTestId("scene-plain-toggle").click();
  await scene.getByTestId("scene-begin").click();
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
  for (let round = 1; round <= 3; round++) {
    const options = scene.getByTestId("scene-option");
    // The weakest-looking answer: the last line offered (the room is lost on purpose).
    await options.last().locator("[data-choice]").click();
    await expect(scene.getByTestId("scene-continue")).toBeVisible({ timeout: 15_000 });
    await scene.getByTestId("scene-continue").click();
  }
  const result = scene.getByTestId("scene-result");
  await expect(result).toBeVisible({ timeout: 15_000 });
  await page.screenshot({ path: `${SHOTS}/debate-result-${await result.getAttribute("data-outcome")}.png` });
  await result.getByTestId("why-button").click();
  const why = page.locator(".why-sheet");
  await expect(why).toBeVisible();
  await expect(why.getByTestId("why-decided")).toBeVisible();
  await why.getByTestId("why-decided").scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${SHOTS}/debate-why-${await result.getAttribute("data-outcome")}.png` });
});

test("a debate's record line names what the player's law did", async ({ browser }, info) => {
  test.skip(!SHOTS || info.project.name !== "phone", "screenshots on request, phone only");
  test.setTimeout(600_000);
  mkdirSync(SHOTS ?? ".", { recursive: true });
  const page = await phone(browser);
  await swapRound(page);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await quickMode(page);
  await startRun(page, SEED, false);
  await playTo(page, TURN);
  const pocket = await openPocket(page, "today");
  await pocket.locator("[data-need='scene']").first().locator(".rw-main").click();
  const scene = page.getByTestId("scene");
  await expect(scene).toBeVisible();
  if ((await scene.getAttribute("data-mode")) === "plain") await scene.getByTestId("scene-plain-toggle").click();
  await page.evaluate(() => ((window as unknown as { __swapRound: boolean }).__swapRound = true));
  await scene.getByTestId("scene-begin").click();
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
  // The fixture is the debate's second round: past the first round's close.
  await scene.getByTestId("scene-continue").click();
  const line = scene.getByTestId("scene-option").filter({ hasText: /paid per person|homes|jobs added|rents held|damage cut|service .*better|low incomes up/i });
  await expect(line.first()).toBeVisible();
  await page.screenshot({ path: `${SHOTS}/debate-record-line.png` });
});
