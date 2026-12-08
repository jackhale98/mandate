import { mkdirSync } from "node:fs";
import { devices, type Browser, type Page, type TestInfo } from "@playwright/test";
import { expect, test } from "./csp";
import { endTurnSettled, startRun } from "./midrun";
import { openPocket, pocketMenu } from "./pocket";
import { seedFor } from "./seeds";

// Today's crises as arcs (STAGED_ARCS A6): a crisis is told by an arc, and
// the career card says how it ended. A real world (`crisis_arc_ends_early` in
// tests/seeds.json, which the Rust side checks: idle play ends an arc that
// told one of the town's crises within twelve turns, after a turn whose end
// found it running): the spec ends turns, opens the crisis arc's sheet while
// it runs (its stage, where it stands), then steps away after twelve turns
// and finds the crisis named beside the arc's ending on the card. Nothing
// here decides a line: the crisis the run told is the engine's
// (`crates/mandate-protocol/src/card.rs`).
//
// On the phone project the game runs in an iPhone 13's viewport (390 × 664,
// touch, device scale 3). `CRISIS_SHOTS=<dir>` saves the sheet and the card.

const SHOTS = process.env.CRISIS_SHOTS;
/** `CRISIS_CARD_TURNS` (crates/mandate-seeds/src/requirements.rs). */
const TURNS = 12;
/** The crisis arcs' titles as the base pack's English names them. */
const CRISIS_ARC = /lost jobs|the debts|the clear-up|after the water|the sinkhole|the plant|the plans for/i;

async function pageFor(browser: Browser, page: Page, info: TestInfo): Promise<Page> {
  if (info.project.name !== "phone") return page;
  const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
  const ctx = await browser.newContext({ ...iphone, baseURL: info.project.use.baseURL });
  return ctx.newPage();
}

test("a crisis told by an arc: its sheet while it runs, and the card names it beside the ending", async ({ browser, page: first }, info) => {
  test.setTimeout(360_000);
  const page = await pageFor(browser, first, info);
  await page.emulateMedia({ reducedMotion: "reduce" });
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  const shot = (name: string) => (SHOTS ? page.screenshot({ path: `${SHOTS}/${info.project.name}-${name}.png` }) : Promise.resolve(Buffer.alloc(0)));

  await startRun(page, seedFor("crisis_arc_ends_early"), false);
  let sheetSeen = false;
  for (let t = 0; t < TURNS; t++) {
    await endTurnSettled(page);
    if (sheetSeen) continue;
    // While the crisis arc runs, its row is on Today; its sheet says where it stands.
    const pocket = await openPocket(page, "today");
    const row = pocket.locator("[data-testid^='arc-row-']").filter({ hasText: CRISIS_ARC }).first();
    if ((await row.count()) > 0) {
      await row.locator(".rw-main").first().click();
      const sheet = page.getByTestId("arc-sheet");
      await expect(sheet).toBeVisible();
      await expect(sheet.getByTestId("arc-stage")).not.toBeEmpty();
      await expect(sheet).not.toContainText("⟦");
      await shot("story-sheet-stage");
      sheetSeen = true;
      await sheet.getByRole("button", { name: "Close" }).first().click();
    }
    if ((await page.getByTestId("pocket").count()) > 0) await page.getByTestId("pocket").getByRole("button", { name: "Close" }).first().click();
  }
  expect(sheetSeen, "the crisis arc's row on Today").toBe(true);

  // Step away: the card names the crisis beside the arc's ending.
  await (await pocketMenu(page)).getByTestId("open-step-away").click();
  await page.getByTestId("step-away-yes").click();
  const card = page.getByTestId("epilogue").getByTestId("career-card");
  await expect(card).toBeVisible({ timeout: 90_000 });
  const told = card.getByTestId("card-arcs").locator("li[data-crisis='true']").first();
  await expect(told).toBeVisible();
  await expect(told).toHaveText(/^(Jobs disappearing|Recovering from disaster|Housing squeeze|Fiscal hole): /);
  await expect(card).not.toContainText("⟦");
  await told.scrollIntoViewIfNeeded();
  await shot("card-crisis-ending");
  // No sideways scroll on a phone.
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(wide).toBeLessThanOrEqual(0);
});
