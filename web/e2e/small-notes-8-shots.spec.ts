import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { startRun } from "./midrun";
import { quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// Screenshots of small notes 8 for review, at a phone's width (390 px, scale
// 2): the paper's story of a vote on a policy-family law, which names the
// family whole (its plant, its place), and a talk beat at a hotspot (the
// steward's corner or the manager's desk at the works). Not a check: runs only
// with SHOTS=<dir>, on the phone project. A family law's vote and an arc's
// talk beat take a career to reach, so the paper and the beat are the engine's
// own views (src/components/fixtures/pocket/newspaper-family-law.json, written
// by crates/mandate-wasm/tests/press_work.rs; src/interior/fixtures/talk-beat.json,
// by crates/mandate-wasm/tests/talk_hotspot.rs), put in place of the running
// game's answers as they come back from the worker. The beat is given to the
// first of the works' people (`here_as: works`), who then takes the steward's
// spot, else to the one presiding (the manager's).

const dir = process.env.SHOTS;
test.skip(!dir, "screenshots only with SHOTS=<dir>");
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });

const here = path.dirname(fileURLToPath(import.meta.url));
const read = (p: string) => readFileSync(path.join(here, "../src", p), "utf8");
const WORKS = ["factory", "mill", "mine", "quarry", "oil_field", "port"];

/** Answer the place panel's paper, and the works' talk beats, with the fixtures. */
async function swapAnswers(page: Page) {
  await page.addInitScript(
    ({ paper, beat }) => {
      const Base = window.Worker;
      class Swapped extends Base {
        override set onmessage(f: ((ev: MessageEvent) => void) | null) {
          super.onmessage = (ev: MessageEvent) => {
            const m = ev.data as { type?: string; json?: string };
            if (m?.type === "response" && typeof m.json === "string") {
              const res = JSON.parse(m.json) as { result: { status: string; body?: { kind: string; payload: Record<string, unknown> } } };
              const body = res.result?.body;
              if (body?.kind !== "place") return f?.(ev);
              const p = body.payload as { newspaper?: unknown; here_as?: string[]; people?: { id: number | null }[]; talks_here?: unknown[] };
              if (p.newspaper) p.newspaper = JSON.parse(paper) as unknown;
              const roles = p.here_as ?? [];
              const at = ["works", "presiding"].map((r) => roles.findIndex((x, i) => x === r && p.people?.[i]?.id != null)).find((i) => i >= 0);
              if (at !== undefined && p.people?.[at]?.id != null) p.talks_here = [{ ...(JSON.parse(beat) as object), person: p.people[at].id }];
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
    { paper: read("components/fixtures/pocket/newspaper-family-law.json"), beat: read("interior/fixtures/talk-beat.json") },
  );
}

async function settle(page: Page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined)));
  });
}

test("a family law's vote in the paper, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(180_000);
  await swapAnswers(page);
  await quickMode(page);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await startRun(page, "4242");
  const pocket = await showPlaces(page);
  const office = (await pocket.getByTestId("spot-news_office").count()) > 0 ? "spot-news_office" : "spot-town_hall";
  const spot = pocket.getByTestId(office).first();
  await spot.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await spot.click();
  const paper = page.getByTestId("newspaper");
  await expect(paper).toBeVisible({ timeout: 30_000 });
  const story = paper.getByTestId("article").first();
  await expect(story).toBeVisible();
  await expect(paper).not.toContainText("⟦");
  await expect(paper).not.toContainText("{");
  await story.scrollIntoViewIfNeeded();
  await settle(page);
  await page.screenshot({ path: `${dir}/small-notes-8-family-law-390.png` });
});

test("a talk beat at a hotspot in the works, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(240_000);
  await swapAnswers(page);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("town_with_the_round_ten_rooms"));
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
  const pocket = await showPlaces(page);
  await pocket.locator(WORKS.map((k) => `[data-testid='spot-${k}']`).join(", ")).first().click();
  await expect(page.locator("[data-testid='interior'][data-recipe='interior.works'][data-ready='1']")).toBeVisible({ timeout: 60_000 });
  const hotspots = await page.evaluate(() => (window as unknown as { __interior?: { hotspots: string[] } }).__interior?.hotspots ?? []);
  const id = hotspots.includes("stewards_corner") ? "stewards_corner" : "managers_desk";
  const tile = id === "stewards_corner" ? { x: 1, y: 6 } : { x: 1, y: 1 };
  const at = await page.evaluate((t) => (window as unknown as { __interior?: { view: { tileToScreen(t: { x: number; y: number }): { x: number; y: number } } } }).__interior?.view.tileToScreen(t), tile);
  const stage = await page.locator(".interior-stage").boundingBox();
  if (!at || !stage) throw new Error("no room");
  await page.touchscreen.tap(stage.x + at.x, stage.y + at.y);
  const sheet = page.getByTestId("interior-hotspot");
  await expect(sheet).toHaveAttribute("data-hotspot", id, { timeout: 15_000 });
  const talk = sheet.getByTestId("hotspot-talk");
  await expect(talk).toBeVisible();
  await expect(talk.locator("[data-testid^='hotspot-talk-beat-']")).toHaveCount(1);
  await expect(sheet).not.toContainText("⟦");
  await settle(page);
  await page.screenshot({ path: `${dir}/small-notes-8-talk-beat-390.png` });
});
