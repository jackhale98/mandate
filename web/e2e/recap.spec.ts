import { mkdirSync } from "node:fs";
import { devices, type Browser, type Page, type TestInfo } from "@playwright/test";
import { expect, test } from "./csp";
import { openPocket, pocketMenu, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// The night's recap, "While you were away" (M6 checklist): after the night's
// passage, one sheet says what happened overnight and why. A real world
// (`player_homes_bill_builds_early` in tests/seeds.json: the player drafts the
// affordable housing programme on the first turn, introduces it, and the
// council votes on it within a few turns): the spec ends turns until the sheet
// opens on the night of that vote, reads its count by party and why it went
// the way it did, taps the bill and is walked to where it is voted on; then,
// in a second run, it finds the recap of an ordinary night in the newspaper
// and in the Notebook's Town tab. Nothing here decides a line: they are the
// engine's (`crates/mandate-protocol/src/recap.rs`).
//
// The sheet opens by itself after every turn unless the player turns it off
// (playtest of 2026-12-15: it was off under automation and on quiet nights).
// The suite turns it off for the other specs (`playwright.config.ts`), so
// their End turn is unchanged; this spec turns it on again, or clears it to
// see the default. On the phone project the
// game runs at 390 × 844, touch, device scale 2. `RECAP_SHOTS=<dir>` saves
// the sheets.

const SHOTS = process.env.RECAP_SHOTS;
const TURNS = 12;
/** Text a player must never be shown: a missing key or an unfilled argument. */
const RAW = /⟦|\{\s*\$/;

async function pageFor(browser: Browser, page: Page, info: TestInfo): Promise<Page> {
  if (info.project.name !== "phone") return page;
  const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
  const ctx = await browser.newContext({ ...iphone, viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, baseURL: info.project.use.baseURL });
  return ctx.newPage();
}

async function recapAfterTurn(page: Page) {
  await page.addInitScript(() => {
    try {
      localStorage.setItem("mandate.recapAfterTurn", "1");
    } catch {
      // Storage blocked: the default applies.
    }
  });
}

/** The player's own default: no setting stored (the suite's "0" cleared). */
async function recapByDefault(page: Page) {
  await page.addInitScript(() => {
    try {
      localStorage.removeItem("mandate.recapAfterTurn");
    } catch {
      // Storage blocked: the default applies.
    }
  });
}

async function begin(page: Page, seed: string) {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
}

/** End a turn: the night plays, then the recap opens if the night held something. Returns whether it opened. */
async function endTurn(page: Page): Promise<boolean> {
  const passage = page.getByTestId("turn-passage");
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
  // The recap is asked for once the desk is fresh; give it a moment to arrive.
  await page.waitForTimeout(400);
  return (await page.getByTestId("recap").count()) > 0;
}

/** The sheet fits the screen: no sideways scroll, no raw keys. */
async function readable(page: Page) {
  const sheet = page.getByTestId("recap");
  await expect(sheet).toBeVisible();
  await expect(sheet).not.toContainText(RAW);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(wide).toBeLessThanOrEqual(0);
  const box = await sheet.boundingBox();
  const width = page.viewportSize()?.width ?? 0;
  expect(box && box.x >= 0 && box.x + box.width <= width + 0.5, `the sheet at ${JSON.stringify(box)} in ${width}`).toBe(true);
}

test("the night of the player's vote: the recap names the count by party, why, and goes to the bill", async ({ browser, page: first }, info) => {
  test.setTimeout(600_000);
  const page = await pageFor(browser, first, info);
  await recapAfterTurn(page);
  await quickMode(page);
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  const shot = (name: string) => (SHOTS ? page.screenshot({ path: `${SHOTS}/${info.project.name}-${name}.png` }) : Promise.resolve(Buffer.alloc(0)));
  await begin(page, seedFor("player_homes_bill_builds_early"));

  // Draft the affordable housing programme at its defaults and introduce it (in quick mode, from the town hall's panel).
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

  // End turns until the recap opens on the night the council voted on it.
  const sheet = page.getByTestId("recap");
  const vote = sheet.getByTestId("recap-vote");
  let found = false;
  for (let t = 0; t < TURNS && !found; t++) {
    if (!(await endTurn(page))) continue;
    await readable(page);
    found = (await vote.count()) > 0;
    if (!found) {
      await sheet.getByTestId("recap-close").click();
      await expect(sheet).toHaveCount(0);
    }
  }
  expect(found, `the recap named the council's vote within ${TURNS} turns`).toBe(true);

  // The vote leads, with its count, by party, and why.
  const groups = sheet.locator("[data-testid^='recap-group-']");
  await expect(groups.first()).toHaveAttribute("data-testid", /recap-group-(you|vote)/);
  const item = sheet.getByTestId("recap-item").filter({ has: page.getByTestId("recap-vote") }).first();
  await expect(item).toContainText("Affordable housing program");
  await expect(item).toContainText(/\d+ to \d+/);
  await expect(item.getByTestId("recap-blocs").locator("li").first()).toBeVisible();
  await expect(item.getByTestId("recap-why")).toContainText("It was your bill.");
  await expect(item.getByTestId("recap-why")).toContainText(/decided it|free vote|votes? (to spare|short)|exactly the votes/);
  await shot("busy");

  await sheet.getByTestId("recap-close").click();
  await expect(sheet).toHaveCount(0);

  // Back in the default mode (walking first), the Notebook's Town tab opens the same night again, and
  // tapping the vote walks the player to where it is voted on: into the chamber's room, or its panel.
  const menu = await pocketMenu(page);
  await expect(menu.getByTestId("quick-mode")).toHaveAttribute("aria-pressed", "true");
  await menu.getByTestId("quick-mode").click();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("mandate.quickMode"))).toBe("0");
  const pocket = await openPocket(page, "town");
  await pocket.getByTestId("notebook-recap").click();
  await readable(page);
  const again = sheet.getByTestId("recap-item").filter({ has: page.getByTestId("recap-vote") }).first();
  await expect(again).toContainText("Affordable housing program");
  await again.getByTestId("recap-go").click();
  await expect(sheet).toHaveCount(0);
  await expect(page.locator("[data-testid='interior'][data-ready='1'], [data-testid='place-panel']").first()).toBeVisible({ timeout: 60_000 });
});

test("an ordinary night: the recap is in the newspaper and the Notebook", async ({ browser, page: first }, info) => {
  test.setTimeout(300_000);
  const page = await pageFor(browser, first, info);
  await quickMode(page);
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  const shot = (name: string) => (SHOTS ? page.screenshot({ path: `${SHOTS}/${info.project.name}-${name}.png` }) : Promise.resolve(Buffer.alloc(0)));
  await begin(page, seedFor("player_homes_bill_builds_early"));

  // With the setting off (as the suite sets it), End turn opens nothing more.
  expect(await endTurn(page)).toBe(false);

  // The Notebook's Town tab offers it.
  const pocket = await openPocket(page, "town");
  await pocket.getByTestId("notebook-recap").click();
  const sheet = page.getByTestId("recap");
  await readable(page);
  await expect(sheet).toContainText("While you were away");
  await expect(sheet.getByTestId("recap-close")).toBeVisible();
  await shot("quiet");
  await sheet.getByTestId("recap-close").click();
  await expect(sheet).toHaveCount(0);

  // The newspaper's front has last night's lines, and the whole recap a tap away.
  await showPlaces(page);
  const office = (await page.getByTestId("spot-news_office").count()) > 0 ? "spot-news_office" : "spot-town_hall";
  const spot = page.getByTestId(office).first();
  await spot.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await spot.click();
  const paper = page.getByTestId("newspaper");
  await expect(paper).toBeVisible({ timeout: 30_000 });
  const front = paper.getByTestId("recap-front");
  await expect(front).toBeVisible();
  await expect(front).toContainText("Last night");
  await expect(front).not.toContainText(RAW);
  await front.getByTestId("recap-open").click();
  await readable(page);
});

test("by default the recap opens after every End turn, quiet nights too", async ({ browser, page: first }, info) => {
  test.setTimeout(300_000);
  const page = await pageFor(browser, first, info);
  await recapByDefault(page);
  await quickMode(page);
  await begin(page, seedFor("player_homes_bill_builds_early"));
  const sheet = page.getByTestId("recap");
  for (let t = 0; t < 2; t++) {
    expect(await endTurn(page), `the recap opened after turn ${t + 1}`).toBe(true);
    await readable(page);
    await expect(sheet).toContainText("While you were away");
    if (SHOTS) await page.screenshot({ path: `${SHOTS}/${info.project.name}-default-${t + 1}.png` });
    await sheet.getByTestId("recap-close").click();
    await expect(sheet).toHaveCount(0);
  }
});
