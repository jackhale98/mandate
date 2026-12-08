import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { startRun } from "./midrun";
import { pocketMenu } from "./pocket";

// Screenshots of a scheme's next move (E4) for review: the story sheet and
// the arc sheet at the iPhone 13's size (390 px, 3x) and at 320 px, with the
// plans known (the move) and only heard of (a lead). Not a check: runs only
// with SCHEME_SHOTS=<dir>, on the phone project. A scheme whose plans the
// player knows takes a career to reach, so the story and arc answers are the
// engine's own views of one (src/components/fixtures/pocket/*scheme*.json,
// written by crates/mandate-wasm/tests/schemes.rs), put in place of the
// running game's answers as they come back from the worker.

const dir = process.env.SCHEME_SHOTS;
test.skip(!dir, "screenshots only with SCHEME_SHOTS=<dir>");
test.use({ viewport: { width: 390, height: 664 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true });

const fixtures = path.join(path.dirname(fileURLToPath(import.meta.url)), "../src/components/fixtures/pocket");
const read = (name: string) => readFileSync(path.join(fixtures, name), "utf8");

/** Answer the story and arc queries with the fixtures (`window.__arcMode` picks known or heard). */
async function swapAnswers(page: Page) {
  await page.addInitScript(
    ({ story, known, heard }) => {
      const w = window as unknown as { __arcMode: string; Worker: typeof Worker };
      w.__arcMode = "known";
      const Base = window.Worker;
      class Swapped extends Base {
        private kinds = new Map<number, string>();
        override postMessage(message: unknown, transfer?: unknown) {
          const m = message as { type?: string; json?: string };
          if (m?.type === "request" && typeof m.json === "string") {
            const r = JSON.parse(m.json) as { request_id: number; body: { kind: string; payload?: { type?: string } } };
            const t = r.body?.payload?.type;
            if (r.body?.kind === "query" && (t === "story" || t === "arc")) this.kinds.set(r.request_id, t);
          }
          return (super.postMessage as (m: unknown, t?: unknown) => void)(message, transfer);
        }
        override set onmessage(f: ((ev: MessageEvent) => void) | null) {
          super.onmessage = (ev: MessageEvent) => {
            const m = ev.data as { type?: string; json?: string };
            if (m?.type === "response" && typeof m.json === "string") {
              const res = JSON.parse(m.json) as { request_id: number; result: { status: string; body?: unknown } };
              const kind = this.kinds.get(res.request_id);
              if (kind && res.result.status === "ok") {
                const payload = JSON.parse(kind === "story" ? story : w.__arcMode === "heard" ? heard : known) as unknown;
                res.result.body = { kind, payload };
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
    },
    { story: read("story-scheme.json"), known: read("arc-scheme.json"), heard: read("arc-scheme-heard.json") },
  );
}

async function settle(page: Page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined)));
  });
}

test("a scheme's next move and its lead, at 390 and 320 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone sizes");
  test.setTimeout(180_000);
  await swapAnswers(page);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await startRun(page, "4242");
  for (const width of [390, 320]) {
    await page.setViewportSize({ width, height: 664 });
    await page.evaluate(() => ((window as unknown as { __arcMode: string }).__arcMode = "known"));
    await (await pocketMenu(page)).getByTestId("open-story").click();
    const story = page.getByTestId("story-sheet");
    await expect(story.getByTestId("story-next-move").first()).toBeVisible();
    await story.getByTestId("story-next-move").first().scrollIntoViewIfNeeded();
    await settle(page);
    await page.screenshot({ path: `${dir}/scheme-story-${width}.png` });
    // The scheme's own sheet, from its title.
    await story.locator("[data-testid='story-arc']", { has: page.getByTestId("story-next-move") }).getByTestId("story-open-arc").click();
    const sheet = page.getByTestId("arc-sheet");
    await expect(sheet.getByTestId("arc-next-move")).toBeVisible();
    await expect(sheet).not.toContainText("⟦");
    const fits = await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
    expect(fits, `no sideways scroll at ${width} px`).toBe(true);
    await settle(page);
    await page.screenshot({ path: `${dir}/scheme-next-move-${width}.png` });
    await sheet.getByRole("button", { name: "Close" }).click();
    await expect(sheet).toHaveCount(0);
    // Heard of only: the lead.
    await page.evaluate(() => ((window as unknown as { __arcMode: string }).__arcMode = "heard"));
    if ((await story.count()) === 0) await (await pocketMenu(page)).getByTestId("open-story").click();
    await story.locator("[data-testid='story-arc']", { has: page.getByTestId("story-next-move") }).getByTestId("story-open-arc").click();
    await expect(sheet.getByTestId("arc-lead-only")).toBeVisible();
    await expect(sheet.getByTestId("arc-next-move")).toHaveCount(0);
    await settle(page);
    await page.screenshot({ path: `${dir}/scheme-lead-${width}.png` });
    await sheet.getByRole("button", { name: "Close" }).click();
    await expect(sheet).toHaveCount(0);
    if ((await story.count()) > 0) await story.getByRole("button", { name: "Close" }).first().click();
  }
});
