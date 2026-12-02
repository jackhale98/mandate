import { mkdirSync } from "node:fs";
import { devices, type Browser, type Page, type TestInfo } from "@playwright/test";
import { expect, test } from "./csp";
import { pocketMenu, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// The player's mark (M6 checklist, "The player's impact", item 3, "make it
// visible"): the turn's passage and the career card name what changed in the
// town because of the player. A real world (`player_homes_bill_enacted_early`
// in tests/seeds.json, which the Rust side checks: the player drafts the
// affordable housing programme at its defaults on the first turn and
// introduces it, and it is enacted within the turns it names): the spec drafts
// and introduces the bill from the town hall's panel, ends turns until the
// passage tells what the bill changed (the change, then "You brought it in"),
// then steps away and finds the bill on the career card. Nothing here decides
// a line: they are the engine's (`crates/mandate-protocol/src/mark.rs`).
//
// On the phone project the game runs in an iPhone 13's viewport (390 × 664,
// touch, device scale 3). `MARK_SHOTS=<dir>` saves the passage and the card.

const SHOTS = process.env.MARK_SHOTS;
const TURNS = 16;

/** The page to play on: the project's own, or on the phone project a fresh iPhone 13 (Chromium with its viewport, touch and scale). */
async function pageFor(browser: Browser, page: Page, info: TestInfo): Promise<Page> {
  if (info.project.name !== "phone") return page;
  const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
  const ctx = await browser.newContext({ ...iphone, baseURL: info.project.use.baseURL });
  return ctx.newPage();
}

test("the player's own bill passes: the passage and the card say what it changed", async ({ browser, page: first }, info) => {
  test.setTimeout(360_000);
  const page = await pageFor(browser, first, info);
  await quickMode(page);
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  const shot = (name: string) => (SHOTS ? page.screenshot({ path: `${SHOTS}/${info.project.name}-${name}.png` }) : Promise.resolve(Buffer.alloc(0)));

  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("player_homes_bill_enacted_early"));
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

  // End turns until the passage tells what the bill changed.
  const passage = page.getByTestId("turn-passage");
  const mark = page.getByTestId("turn-passage-mark");
  let told = "";
  for (let t = 0; t < TURNS && !told; t++) {
    const before = await page.locator(".gamebar-date strong").textContent();
    await page.getByRole("button", { name: "End turn" }).click();
    // The card shows the mark while the night lasts, else the passage simply ends.
    await expect
      .poll(async () => ((await mark.count()) > 0 ? "mark" : (await passage.count()) === 0 ? "done" : "waiting"), { timeout: 60_000, intervals: [100] })
      .not.toBe("waiting");
    if ((await mark.count()) > 0) {
      told = (await mark.textContent()) ?? "";
      await expect(mark).toContainText("Your mark");
      await expect(mark).toContainText("Affordable housing programme");
      await expect(mark).toContainText("You brought it in");
      await expect(mark).not.toContainText("⟦");
      // The lines stay inside the screen.
      const box = await mark.boundingBox();
      const width = page.viewportSize()?.width ?? 0;
      expect(box && box.x >= 0 && box.x + box.width <= width + 0.5, `the mark at ${JSON.stringify(box)} in ${width}`).toBe(true);
      await shot("passage");
      // A tap carries on.
      await passage.click();
    }
    await expect(passage).toHaveCount(0, { timeout: 30_000 });
    await expect(page.locator(".gamebar-date strong")).not.toHaveText(before ?? "", { timeout: 30_000 });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  }
  expect(told, `the passage named the bill within ${TURNS} turns`).not.toBe("");

  // Step away: the career card names the bill among what the player changed.
  await (await pocketMenu(page)).getByTestId("open-step-away").click();
  await page.getByTestId("step-away-yes").click();
  const card = page.getByTestId("epilogue").getByTestId("career-card");
  await expect(card).toBeVisible({ timeout: 120_000 });
  const impact = card.getByTestId("card-impact");
  await expect(impact).toContainText("Affordable housing programme");
  await expect(impact).toContainText("You brought it in");
  await expect(card).not.toContainText("⟦");
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(wide).toBeLessThanOrEqual(0);
  await impact.evaluate((el) => el.closest("section")?.scrollIntoView({ block: "start" }));
  await page.waitForTimeout(300);
  await shot("card");
});
