import { mkdirSync } from "node:fs";
import { devices, type Browser, type Page, type TestInfo } from "@playwright/test";
import { expect, test } from "./csp";
import { quickMode } from "./pocket";
import { seedFor } from "./seeds";

// "If you don't vote you should just be absent" (owner, 2026-12-15). A real world
// (`absent_from_a_vote_early` in tests/seeds.json: within a few idle turns a vote of the player's council is held
// before the next turn on a bill they have declared no vote on): End turn's note names the vote they will miss with
// "Vote now"; "Vote now" goes to the chamber, where the player's own row on the whip reads absent and the forecast
// says it counts them absent; ending the turn without voting, the night's recap says they were absent. Nothing here
// decides a line: they are the engine's (`policy::ballot_of`, `pocket::absent_votes`, `recap`).
//
// Phone first: 390 × 844, touch, device scale 2. `ABSENT_SHOTS=<dir>` saves the note and the row.

const SHOTS = process.env.ABSENT_SHOTS;
const TURNS = 6;
/** Text a player must never be shown: a missing key or an unfilled argument. */
const RAW = /⟦|\{\s*\$/;

async function phone(browser: Browser, info: TestInfo): Promise<Page> {
  const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
  const ctx = await browser.newContext({ ...iphone, viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, baseURL: info.project.use.baseURL });
  return ctx.newPage();
}

/** End a turn: the night plays; closes the recap if it opened, unless asked to keep it. */
async function endTurn(page: Page, keepRecap = false) {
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
  await page.waitForTimeout(400);
  const sheet = page.getByTestId("recap");
  if (!keepRecap && (await sheet.count()) > 0) {
    await sheet.getByTestId("recap-close").click();
    await expect(sheet).toHaveCount(0);
  }
}

test("a vote the player has not declared: End turn notes it, the whip reads absent, the recap says so", async ({ browser }, info) => {
  test.skip(info.project.name !== "phone", "phone first: the phone project runs it");
  test.setTimeout(600_000);
  const page = await phone(browser, info);
  // The recap opens by itself after a turn (the setting is off for a webdriver by default).
  await page.addInitScript(() => {
    try {
      localStorage.setItem("mandate.recapAfterTurn", "1");
    } catch {
      // Storage blocked: the default applies.
    }
  });
  await quickMode(page);
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  const shot = (name: string) => (SHOTS ? page.screenshot({ path: `${SHOTS}/absent-${name}.png` }) : Promise.resolve(Buffer.alloc(0)));

  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("absent_from_a_vote_early"));
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });

  // End turns until End turn's note names a vote the player would miss.
  const note = page.getByTestId("absent-note");
  for (let t = 0; t < TURNS && (await note.count()) === 0; t++) await endTurn(page);
  await expect(note, `a vote of the player's body within ${TURNS} turns`).toBeVisible();
  await expect(note).toContainText(/You'll be absent from the vote on .+\./);
  await expect(note).not.toContainText(RAW);
  // Small, beside the bar: on the screen, no sideways scroll, End turn still there and enabled (it never blocks).
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(wide).toBeLessThanOrEqual(0);
  const box = await note.boundingBox();
  expect(box && box.height <= 120, `the note is one slim line: ${JSON.stringify(box)}`).toBe(true);
  await expect(page.getByTestId("end-turn")).toBeEnabled();
  await shot("endturn");
  const bill = ((await note.locator("span").first().textContent()) ?? "").replace(/^You'll be absent from the vote on /, "").replace(/( and .*)?\.$/, "");

  // "Vote now" goes to the chamber: the player's row reads absent, and the forecast says it counts them absent.
  await note.getByTestId("absent-vote-now").click();
  const panel = page.getByTestId("place-panel");
  await expect(panel).toBeVisible({ timeout: 30_000 });
  const whip = panel.getByTestId("whip");
  await expect(whip).toBeVisible();
  const select = whip.locator("select");
  if ((await select.count()) > 0) await select.selectOption({ label: bill });
  const mine = whip.getByTestId("whip-absent");
  await expect(mine).toHaveText("You · Absent until you vote");
  await expect(whip.getByTestId("forecast-absent")).toContainText("Until you vote, you are counted absent");
  await expect(whip.getByTestId("your-vote")).toBeVisible();
  await mine.scrollIntoViewIfNeeded();
  await shot("row");
  await panel.getByRole("button", { name: "Close" }).first().click();
  await expect(panel).toHaveCount(0);

  // End the turn without voting: the night's recap says the player was absent, never that they voted.
  await expect(note).toBeVisible();
  await endTurn(page, true);
  const sheet = page.getByTestId("recap");
  await expect(sheet).toBeVisible();
  const item = sheet.getByTestId("recap-item").filter({ has: page.getByTestId("recap-vote") }).filter({ hasText: bill }).first();
  await expect(item).toBeVisible();
  await expect(item.getByTestId("recap-why")).toContainText("You were absent: you had not declared a vote.");
  await expect(item).not.toContainText("You voted");
  await expect(sheet).not.toContainText(RAW);
  await shot("recap");
});
