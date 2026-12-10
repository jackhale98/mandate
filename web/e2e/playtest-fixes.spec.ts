import { expect, test, type Page } from "@playwright/test";
import { playTo, startRun } from "./midrun";
import { openAgenda, openPocket, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// Playtest fixes 1 (the iPhone playtest), on a phone at 390 px:
//
// - bug 1, one calendar: a decision's countdown counts from the day the bar
//   shows, and its date is never before it;
// - bug 2, no raw `{ $plant }`: a family bill drafted and introduced is named
//   whole in the town hall form's bill list and in Today;
// - bug 3, sheets after an action: the proposal sheet shows the draft's
//   result with "Introduce to council" in place of its button, and the town
//   hall form its outcome with its button spent.
//
// `SHOTS=<dir>` saves the views (390 x 844, scale 2) for the progress note.
// The world is the guard's (tests/seeds.json, `family_bill_with_slots`: family
// proposals with slots at the town hall within four turns).
const SEED = seedFor("family_bill_with_slots");
const shots = process.env.SHOTS;
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });
test.beforeEach(async ({ page }) => quickMode(page));

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

async function shot(page: Page, name: string) {
  if (shots) await page.screenshot({ path: `${shots}/${name}.png` });
}

/** The bar's day as a day of the year (the fictional calendar has no leap years). */
async function barDay(page: Page): Promise<number> {
  const text = (await page.locator(".gamebar-date-short").first().textContent()) ?? "";
  const m = /([A-Z][a-z]{2}) (\d+)/.exec(text);
  if (!m) throw new Error(`no date in the bar: ${text}`);
  return dayOfYear(Number(m[2]), MONTHS.indexOf(m[1] ?? ""));
}

function dayOfYear(day: number, month: number): number {
  const lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
  return lengths.slice(0, month).reduce((a, b) => a + b, 0) + day - 1;
}

test("playtest fixes 1: one calendar, whole names, and results where the button was", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "a phone's width");
  test.setTimeout(300_000);
  await startRun(page, SEED);
  await playTo(page, 4);

  // Bug 3 and 2: a family proposal drafted at the town hall.
  const pocket = await showPlaces(page);
  await pocket.getByTestId("spot-town_hall").first().click();
  const hall = page.getByTestId("place-panel");
  await expect(hall).toBeVisible();
  if ((await hall.getByTestId("you-are-here-panel").count()) === 0) await hall.getByRole("button", { name: "Go here" }).click();
  await expect(hall.getByTestId("you-are-here-panel")).toBeVisible();
  const row = hall.getByTestId("desk-proposals").locator('li[data-level]:not([data-level="heard"])').filter({ hasText: /Clean air at|Living wage deal with/ }).first();
  await row.locator("button.rw-go").click();
  const sheet = page.getByTestId("proposal-sheet");
  await expect(sheet.getByTestId("proposal-draft")).toBeEnabled();
  await sheet.getByTestId("proposal-draft").click();
  const result = sheet.getByTestId("proposal-result");
  await expect(result).toHaveAttribute("data-kind", "drafted");
  await expect(result.getByTestId("action-result")).toContainText(/Draft created/);
  // The button that drafted is gone; the next step is there.
  await expect(sheet.getByTestId("proposal-draft")).toHaveCount(0);
  await result.scrollIntoViewIfNeeded();
  await shot(page, "bug3-proposal-drafted-after");
  await result.getByTestId("proposal-introduce").click();
  await expect(result).toHaveAttribute("data-kind", "introduced");
  await expect(result.getByTestId("action-result")).toContainText(/introduced/i);
  await expect(sheet.getByTestId("proposal-introduce")).toHaveCount(0);
  await shot(page, "bug3-proposal-introduced-after");
  expect(await sheet.textContent()).not.toMatch(/\{\s*\$/);
  await sheet.getByRole("button", { name: "Close" }).first().click();
  await expect(sheet).toHaveCount(0);
  if ((await page.getByTestId("place-panel").count()) > 0) await page.getByTestId("place-panel").getByRole("button", { name: "Close" }).first().click();

  // Bug 2: the town hall form names the bill whole.
  let agenda = await openAgenda(page);
  await agenda.getByText("Hold a town hall", { exact: true }).first().click();
  const form = agenda.getByTestId("form-town_hall");
  const options = await form.locator("select").last().locator("option").allTextContents();
  expect(options.join(" | ")).toMatch(/Clean air at|Living wage deal with/);
  expect(options.join(" | ")).not.toMatch(/\{\s*\$/);
  const named = options.find((o) => /Clean air at|Living wage deal with/.test(o)) ?? "";
  await form.locator("select").last().selectOption({ label: named });
  await form.scrollIntoViewIfNeeded();
  await shot(page, "bug2-town-hall-bill-after");
  expect(await page.getByTestId("pocket").textContent()).not.toMatch(/\{\s*\$/);

  // Bug 3: the outcome shows in the form and its button is spent. (The town hall meeting is an
  // exchange scene since EXCHANGE_SCENES §17, its result the scene itself; resting is one tap
  // anywhere, its result in the form.)
  agenda = await openAgenda(page);
  await agenda.getByText("Rest", { exact: true }).first().click();
  let here = agenda.getByTestId("form-rest");
  if ((await here.getByTestId("action-do").textContent())?.trim() !== "Do it") {
    // Away from home: it walks there first, and the result follows the walk.
    await here.getByTestId("action-do").click();
    await expect(page.getByTestId("toast")).toContainText(/rested/i, { timeout: 20_000 });
    await expect(page.getByTestId("walking")).toHaveCount(0);
    agenda = await openAgenda(page);
    await agenda.getByText("Rest", { exact: true }).first().click();
    here = agenda.getByTestId("form-rest");
  }
  await expect(here.getByTestId("action-do")).toHaveText("Do it");
  await here.getByTestId("action-do").click();
  await expect(here.getByTestId("action-result")).toContainText(/rested/i);
  await expect(here.getByTestId("action-do")).toHaveText("Done");
  await expect(here.getByTestId("action-do")).toBeDisabled();
  await shot(page, "bug3-rest-done-after");

  // Bug 1: a decision's countdown from the bar's day, on a date not before it.
  await openPocket(page, "today");
  let decision = page.locator("[data-testid^='need-decision-']").first();
  for (let turn = 5; (await decision.count()) === 0 && turn <= 14; turn++) {
    await playTo(page, turn);
    await openPocket(page, "today");
    decision = page.locator("[data-testid^='need-decision-']").first();
  }
  await decision.scrollIntoViewIfNeeded();
  await expect(decision).toBeVisible();
  await shot(page, "bug1-today-after");
  await decision.locator(".rw-main").first().click();
  const deadline = page.getByTestId("decision-deadline");
  await expect(deadline).toBeVisible();
  const text = (await deadline.textContent()) ?? "";
  const bar = await barDay(page);
  const m = /Decide by ([A-Z][a-z]+) (\d+), \d+ · (\d+) days? left/.exec(text);
  if (m) {
    const due = dayOfYear(Number(m[2]), MONTHS.indexOf((m[1] ?? "").slice(0, 3)));
    const left = Number(m[3]);
    // Counted from the bar (within the year: a deadline is weeks away).
    expect((due - bar + 365) % 365).toBe(left);
    expect(left).toBeGreaterThan(0);
  } else {
    expect(text).toBe("Decide this turn");
  }
  await shot(page, "bug1-decision-after");
});
