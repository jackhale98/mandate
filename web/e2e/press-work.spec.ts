import { mkdirSync } from "node:fs";
import { devices, type Browser, type Page, type TestInfo } from "@playwright/test";
import { expect, test } from "./csp";
import { quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// The press covers the player's work (E5, M6 checklist (b)): the player
// brings in a bill, it becomes law, and the town's paper runs it as a story
// about them, headed by the deed and with a line in the paper's own slant;
// its "Why?" opens the deed's chain. The world is the player's mark's
// (`player_homes_bill_builds_early` in tests/seeds.json: the affordable
// housing programme drafted at its defaults on the first turn is enacted
// within the turns it names). Nothing here decides a line: the story is
// the engine's (`crates/mandate-sim/src/media.rs`, `StorySource::Work`).
//
// On the phone project the game runs in an iPhone 13's viewport (390 × 664,
// touch, device scale 3). `PRESS_SHOTS=<dir>` saves the front page and the
// story's "Why?".

const SHOTS = process.env.PRESS_SHOTS;
const TURNS = 18;
/** Text a player must never be shown: a missing key or an unfilled argument. */
const RAW = /⟦|\{\s*\$/;

/** The page to play on: the project's own, or on the phone project a fresh iPhone 13. */
async function pageFor(browser: Browser, page: Page, info: TestInfo): Promise<Page> {
  if (info.project.name !== "phone") return page;
  const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
  const ctx = await browser.newContext({ ...iphone, baseURL: info.project.use.baseURL });
  return ctx.newPage();
}

test("the player's bill becomes law and the paper runs it as their story", async ({ browser, page: first }, info) => {
  test.setTimeout(600_000);
  const page = await pageFor(browser, first, info);
  await quickMode(page);
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  const shot = (name: string) => (SHOTS ? page.screenshot({ path: `${SHOTS}/${info.project.name}-${name}.png` }) : Promise.resolve(Buffer.alloc(0)));

  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("player_homes_bill_builds_early"));
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });

  // Draft the affordable housing programme at its defaults and introduce it.
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  const panel = page.getByTestId("place-panel");
  const catalog = panel.getByTestId("catalog");
  await catalog.getByRole("button", { name: /Affordable housing/ }).first().click();
  await catalog.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Draft created/);
  await panel.getByTestId("bills").getByRole("button", { name: "Introduce to council" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Bill introduced/);
  await panel.getByRole("button", { name: "Close" }).first().click();
  await expect(panel).toHaveCount(0);

  const passage = page.getByTestId("turn-passage");
  const endTurn = async () => {
    const before = await page.locator(".gamebar-date strong").textContent();
    await page.getByRole("button", { name: "End turn" }).click();
    await expect(passage).toHaveCount(1, { timeout: 10_000 });
    await passage.dispatchEvent("click", undefined, { timeout: 1_000 }).catch(() => undefined);
    await expect(passage).toHaveCount(0, { timeout: 60_000 });
    const night = page.getByTestId("election-night");
    if ((await night.count()) > 0) {
      await night.getByRole("button", { name: "Continue" }).last().click();
      await expect(night).toHaveCount(0);
    }
    await expect(page.locator(".gamebar-date strong")).not.toHaveText(before ?? "", { timeout: 30_000 });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  };

  // End turns until the town's paper runs the law as the player's story.
  const paper = page.getByTestId("newspaper");
  const story = paper.getByTestId("article").filter({ hasText: "brought in by" });
  let found = false;
  for (let t = 0; t < TURNS && !found; t++) {
    await endTurn();
    await showPlaces(page);
    const office = (await page.getByTestId("spot-news_office").count()) > 0 ? "spot-news_office" : "spot-town_hall";
    const spot = page.getByTestId(office).first();
    await spot.evaluate((el) => el.scrollIntoView({ block: "center" }));
    await spot.click();
    await expect(paper).toBeVisible({ timeout: 30_000 });
    found = (await story.count()) > 0;
    if (!found) {
      await page.getByTestId("place-panel").getByRole("button", { name: "Close" }).first().click();
      await expect(page.getByTestId("place-panel")).toHaveCount(0);
    }
  }
  expect(found, `the paper ran the player's law within ${TURNS} turns`).toBe(true);
  const article = story.first();
  await expect(article).toContainText("Affordable housing programme");
  await expect(article).toContainText("about you");
  // The paper's own line, in its slant.
  await expect(article.getByTestId("article-text")).toContainText(/(brought|got) the bill/);
  expect((await paper.innerText()).trim()).not.toMatch(RAW);
  const width = page.viewportSize()?.width ?? 0;
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  const box = await article.boundingBox();
  expect(box && box.x >= 0 && box.x + box.width <= width + 0.5).toBe(true);
  await article.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await page.waitForTimeout(300);
  await shot("front-page");

  // Its "Why?" opens the deed: the law enacted, and the bill the player brought in.
  await article.getByTestId("why-button").click();
  const why = page.getByTestId("why-panel");
  await expect(why).toBeVisible();
  await expect(why.getByTestId("why-step").first()).toBeVisible();
  expect((await why.innerText()).trim()).not.toMatch(RAW);
  await page.waitForTimeout(300);
  await shot("story-why");
});
