import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { startRun } from "./midrun";
import { officeFigures, openPeople, quickMode, showPlaces } from "./pocket";

// Screenshots of story sifting (W3.4) for review, at a phone's width (390
// px, scale 2): a sifted story in the town's paper, and a talk callback (the
// greeting of someone bound in a match). Not a check: runs only with
// SIFT_SHOTS=<dir>, on the phone project. A sifted story takes a year or two
// of play, so the paper and the talk panel are the engine's own views of a
// career (src/components/fixtures/pocket/{newspaper,talk}-sift.json, written
// by crates/mandate-wasm/tests/sift.rs), put in place of the running game's
// answers as they come back from the worker.

const dir = process.env.SIFT_SHOTS;
test.skip(!dir, "screenshots only with SIFT_SHOTS=<dir>");
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });

const fixtures = path.join(path.dirname(fileURLToPath(import.meta.url)), "../src/components/fixtures/pocket");
const read = (name: string) => readFileSync(path.join(fixtures, name), "utf8");

/** Answer the place panel's paper and the talk panel with the fixtures. */
async function swapAnswers(page: Page) {
  await page.addInitScript(
    ({ paper, talk }) => {
      const Base = window.Worker;
      class Swapped extends Base {
        override set onmessage(f: ((ev: MessageEvent) => void) | null) {
          super.onmessage = (ev: MessageEvent) => {
            const m = ev.data as { type?: string; json?: string };
            if (m?.type === "response" && typeof m.json === "string") {
              const res = JSON.parse(m.json) as { result: { status: string; body?: { kind: string; payload: Record<string, unknown> } } };
              const body = res.result?.body;
              if (body?.kind === "place" && body.payload.newspaper) body.payload.newspaper = JSON.parse(paper) as unknown;
              else if (body?.kind === "talk") body.payload = JSON.parse(talk) as Record<string, unknown>;
              else return f?.(ev);
              f?.(new MessageEvent("message", { data: { ...m, json: JSON.stringify(res) } }));
              return;
            }
            f?.(ev);
          };
        }
        override get onmessage() {
          return super.onmessage;
        }
      }
      (window as unknown as { Worker: typeof Worker }).Worker = Swapped;
    },
    { paper: read("newspaper-sift.json"), talk: read("talk-sift.json") },
  );
}

async function settle(page: Page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined)));
  });
}

test("a sifted story in the paper and a talk callback, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(180_000);
  await swapAnswers(page);
  // Places open their panel (the paper) instead of walking in.
  await quickMode(page);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await startRun(page, "4242");

  // The paper, at the news office (else the town hall).
  const pocket = await showPlaces(page);
  const office = (await pocket.getByTestId("spot-news_office").count()) > 0 ? "spot-news_office" : "spot-town_hall";
  const spot = pocket.getByTestId(office).first();
  await spot.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await spot.click();
  const paper = page.getByTestId("newspaper");
  await expect(paper).toBeVisible({ timeout: 30_000 });
  const story = paper.getByTestId("article").filter({ hasText: "kept a promise" });
  await expect(story).toBeVisible();
  await expect(paper).not.toContainText("⟦");
  await story.scrollIntoViewIfNeeded();
  await settle(page);
  await page.screenshot({ path: `${dir}/sift-press-390.png` });
  await page.getByTestId("place-panel").getByRole("button", { name: "Close" }).first().click();
  await expect(page.getByTestId("place-panel")).toHaveCount(0);

  // The talk panel: their greeting is the callback.
  const people = await openPeople(page);
  await officeFigures(people).getByTestId("talk-button").first().click();
  const box = page.getByTestId("talk-panel");
  await expect(box).toBeVisible();
  await expect(box).toContainText("Not many keep their word");
  await expect(box).not.toContainText("⟦");
  await settle(page);
  await page.screenshot({ path: `${dir}/sift-talk-390.png` });
});
