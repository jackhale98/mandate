import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { endTurnSettled, leaveNight, startRun } from "./midrun";
import { openPocket, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// The big moments on the conversation's screen (DEC-121), in the browser with
// the real engine: a decision put by whoever asks, with their words where it
// happens; a crisis's end told by one of its people, before the recap;
// election night counted before it is settled. MOMENT_SHOTS=<dir> keeps
// screenshots.

const SHOTS = process.env.MOMENT_SHOTS;
if (SHOTS) mkdirSync(SHOTS, { recursive: true });
const RAW = /⟦|\b(moment|night|exchange|ui|arc|scene|dilemma)-[a-z]+-/;

async function closePocket(page: Page) {
  const pocket = page.getByTestId("pocket");
  if ((await pocket.count()) > 0) await pocket.getByRole("button", { name: "Close" }).first().click();
  await expect(pocket).toHaveCount(0);
}

async function shot(page: Page, project: string, name: string) {
  if (SHOTS) await page.screenshot({ path: `${SHOTS}/${project}-${name}.png` });
}

/** Nothing runs off the screen, and no name of a text shows in place of it. */
async function fits(page: Page, testId: string) {
  const el = page.getByTestId(testId);
  await expect(el).toBeVisible();
  await expect(el).not.toContainText(RAW);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
  const size = page.viewportSize() ?? { width: 0, height: 0 };
  const buttons = await el.locator("button.dlg-choice:visible").first().boundingBox();
  expect(buttons && buttons.x >= 0 && buttons.x + buttons.width <= size.width, `the first choice at ${JSON.stringify(buttons)}`).toBe(true);
}

test("a decision is put by whoever asks, and going to them adds what they say", async ({ page }, info) => {
  test.setTimeout(300_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await startRun(page, seedFor("decision_waits_early"), false);
  const waiting = () => page.getByTestId("pocket").locator("[data-need='decision']").count();
  for (let t = 0; t < 12; t++) {
    await openPocket(page, "today");
    if ((await waiting()) > 0) break;
    await closePocket(page);
    await endTurnSettled(page);
  }
  await page.getByTestId("pocket-needs").getByRole("button", { name: "Choose" }).first().click();
  const sheet = page.getByTestId("decision-sheet");
  await fits(page, "decision-sheet");
  const speaker = page.getByTestId("decision-speaker");
  await expect(speaker).not.toBeEmpty();
  await shot(page, info.project.name, "decision-away");
  // From afar: their face, and a choice that goes to them. There, they say it.
  const go = sheet.getByTestId("decision-go");
  if ((await go.count()) > 0) {
    await expect(page.getByTestId("decision-bubble")).toHaveCount(0);
    await go.click();
    await expect(page.getByTestId("decision-bubble")).toBeVisible({ timeout: 30_000 });
  }
  await expect(page.getByTestId("decision-bubble")).toBeVisible();
  await fits(page, "decision-sheet");
  await shot(page, info.project.name, "decision-there");
  await sheet.getByTestId("decision-options").locator("li.option button:enabled").first().click();
  await expect(sheet.getByTestId("decision-aftermath")).toBeVisible();
  await expect(sheet.getByTestId("decision-options")).toHaveCount(0);
  await shot(page, info.project.name, "decision-after");
  await page.keyboard.press("Escape");
  await expect(sheet).toHaveCount(0);
});

test("a crisis's end is told by one of its people, then the recap opens", async ({ page }, info) => {
  test.setTimeout(300_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.addInitScript(() => localStorage.setItem("mandate.recapAfterTurn", "1"));
  await startRun(page, seedFor("crisis_arc_ends_early"), false);
  const moment = page.getByTestId("moment");
  const recap = page.getByTestId("recap");
  let told = false;
  for (let t = 0; t < 14 && !told; t++) {
    await endTurnSettled(page);
    await expect(moment.or(recap).first()).toBeVisible({ timeout: 30_000 });
    told = (await moment.count()) > 0;
    if (!told) {
      await recap.getByTestId("recap-close").click();
      await expect(recap).toHaveCount(0);
    }
  }
  expect(told, "a crisis ended and was told").toBe(true);
  await fits(page, "moment");
  await expect(recap).toHaveCount(0);
  await expect(moment.getByTestId("moment-text")).not.toBeEmpty();
  await expect(moment.getByTestId("moment-bubble")).toContainText(/["“]/);
  await expect(moment.getByTestId("moment-continue")).toBeFocused();
  await shot(page, info.project.name, "ending");
  // The keyboard goes on, through whatever else the night held, to the recap; it tells it too.
  const text = ((await moment.getByTestId("moment-text").textContent()) ?? "").slice(0, 40);
  for (let i = 0; i < 6 && (await moment.count()) > 0; i++) await page.keyboard.press("Enter");
  await expect(moment).toHaveCount(0);
  await expect(recap).toBeVisible();
  if ((await recap.getByTestId("recap-more").count()) > 0) await recap.getByTestId("recap-more").click();
  await expect(recap).toContainText(text.trim());
});

test("the first law is told by a member who voted for it, with the count", async ({ page }, info) => {
  test.setTimeout(300_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.addInitScript(() => localStorage.setItem("mandate.recapAfterTurn", "1"));
  // Quick mode: every place from the Places tab, no walking.
  await quickMode(page);
  await startRun(page, seedFor("player_homes_bill_builds_early"), false);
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
  const moment = page.getByTestId("moment");
  const recap = page.getByTestId("recap");
  const law = moment.filter({ hasText: "Your bill is law" });
  for (let t = 0; t < 12 && (await law.count()) === 0; t++) {
    await endTurnSettled(page);
    await expect(moment.or(recap).first()).toBeVisible({ timeout: 30_000 });
    // Anything else the night held comes first, one at a time.
    for (let i = 0; i < 6 && (await moment.count()) > 0 && (await law.count()) === 0; i++) await page.keyboard.press("Enter");
    if ((await law.count()) > 0) break;
    await recap.getByTestId("recap-close").click();
    await expect(recap).toHaveCount(0);
  }
  await fits(page, "moment");
  await expect(law.getByTestId("moment-text")).toContainText(/is law in .+, by \d+ votes to \d+/);
  await expect(law.getByTestId("moment-speaker")).not.toBeEmpty();
  await shot(page, info.project.name, "law");
  await page.keyboard.press("Escape");
  await expect(moment).toHaveCount(0);
  await expect(recap).toBeVisible();
});

test("election night on the ballot: the count, the opponent's words, the party's, then every result", async ({ page }, info) => {
  test.setTimeout(300_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  // The run why.spec.ts plays to its election night (a small world's first term).
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill("4040");
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  const night = page.getByTestId("election-night");
  for (let i = 0; i < 45 && (await night.count()) === 0; i++) await endTurnSettled(page);
  const stage = night.getByTestId("night-stage");
  await fits(page, "night-stage");
  await expect(stage).toHaveAttribute("data-phase", "count");
  await expect(stage).not.toContainText(/You (won|lost)/);
  await shot(page, info.project.name, "night-1");
  const go = stage.getByTestId("night-next");
  await expect(go).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(stage).toHaveAttribute("data-step", "1");
  await expect(stage).not.toContainText(/You (won|lost)/);
  await shot(page, info.project.name, "night-2");
  await page.keyboard.press("Enter");
  await expect(stage).toHaveAttribute("data-phase", "opponent");
  await expect(stage.getByTestId("night-heading")).toContainText(/You (won|lost)/);
  await expect(stage.getByTestId("night-bubble")).toBeVisible();
  await fits(page, "night-stage");
  await shot(page, info.project.name, "night-3");
  await page.keyboard.press("Enter");
  if ((await stage.count()) > 0) {
    await expect(stage).toHaveAttribute("data-phase", "party");
    await shot(page, info.project.name, "night-4");
    await page.keyboard.press("Enter");
  }
  await expect(night.getByTestId("night-results")).toBeVisible();
  await expect(night.getByTestId("my-result")).toBeVisible();
  await leaveNight(page);
});
