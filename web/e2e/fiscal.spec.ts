import type { Page } from "@playwright/test";
import { expect, test } from "./csp";
import { playTo, startRun } from "./midrun";
import { openPocket, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// The town can break (DEC-115). A town already borrowing to pay its bills
// raises its debts as an arc within a few turns (tests/seeds.json,
// `fiscal_arc_early`): the sheet says where the town stands on the fiscal
// ladder, in the engine's words, and "Why?" on the stage walks back through
// the treasury's news to the bills that took the money. The proposal sheet
// says how much of a bill this year's budget can fund, and how the rest is
// paid. `FISCAL_SHOT=<dir>` saves the 390 x 844 views.
const SHOT = process.env.FISCAL_SHOT;

// The town hall's panel is opened from the Places tab: quick mode (otherwise
// a place with a room is walked into, M6 note 6).
test.beforeEach(async ({ page }) => quickMode(page));

/** The debts' arc sheet, from its row on Today, within a few turns. */
async function debtsSheet(page: Page) {
  for (let turn = 2; turn <= 6; turn++) {
    await playTo(page, turn);
    const pocket = await openPocket(page, "today");
    const row = pocket
      .locator("[data-testid^='arc-row-']")
      .filter({ hasText: /debts/i });
    if ((await row.count()) > 0) {
      await row.locator(".rw-main").first().click();
      const sheet = page.getByTestId("arc-sheet");
      await expect(sheet).toBeVisible();
      return sheet;
    }
    await pocket.getByRole("button", { name: "Close" }).first().click();
  }
  throw new Error("the debts were never an arc");
}

test("the town's debts are an arc, and Why walks back to the bills", async ({
  page,
}, info) => {
  test.setTimeout(240_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await startRun(page, seedFor("fiscal_arc_early"));
  const sheet = await debtsSheet(page);
  await expect(sheet.getByTestId("arc-stage")).toContainText(/year's budget/);
  expect(await sheet.textContent()).not.toMatch(/⟦|\{\s*\$/);
  if (SHOT && info.project.name === "phone") {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.screenshot({ path: `${SHOT}/fiscal-arc-390.png` });
  }
  // "Why?" on where it stands: the treasury's news, then what led to it.
  await sheet.getByTestId("why-button").first().click();
  const why = page.getByTestId("why-panel");
  await expect(why).toBeVisible();
  const steps = why.getByTestId("why-step");
  await expect(steps.first()).toBeVisible();
  expect(await steps.count()).toBeGreaterThan(1);
  await expect(why).not.toContainText("⟦");
  await expect(why).toContainText(/budget|borrow|rates|tax|debt/i);
  if (SHOT && info.project.name === "phone")
    await page.screenshot({ path: `${SHOT}/fiscal-why-390.png` });
});

test("the proposal sheet says how much of the bill this year's budget can fund", async ({
  page,
}, info) => {
  test.setTimeout(180_000);
  // A world whose desk has a proposal the budget pays for, six turns in (tests/seeds.json).
  await startRun(page, seedFor("proposal_with_budget_room_at_the_desk"));
  await playTo(page, 6);
  const pocket = await showPlaces(page);
  await pocket.getByTestId("spot-town_hall").first().click();
  const hall = page.getByTestId("place-panel");
  await expect(hall).toBeVisible();
  if ((await hall.getByTestId("you-are-here-panel").count()) === 0)
    await hall.getByRole("button", { name: "Go here" }).click();
  // The first known proposal the budget pays for (a levy pays for itself,
  // and the sheet says so instead).
  const rows = hall
    .getByTestId("desk-proposals")
    .locator('li[data-level]:not([data-level="heard"])');
  await expect(rows.first()).toBeVisible();
  const sheet = page.getByTestId("proposal-sheet");
  const room = sheet.getByTestId("impact-room");
  for (let i = 0; i < (await rows.count()); i++) {
    await rows.nth(i).locator("button.rw-go").click();
    await expect(sheet).toBeVisible();
    await expect(sheet.getByTestId("impact").first()).toBeVisible();
    if ((await room.count()) > 0) break;
    await sheet.getByRole("button", { name: "Close" }).first().click();
    await expect(sheet).toHaveCount(0);
  }
  await expect(room).toHaveText(
    /^This year's budget (can fund \d+% of it|has no room left for it)/,
  );
  await expect(room).not.toContainText("⟦");
  // With no room, the room's line says how it is paid and the standing line gives way to it.
  if (/has no room left/.test((await room.textContent()) ?? ""))
    await expect(sheet.getByTestId("impact-cost").first()).not.toContainText("Paid from the budget as it stands");
  if (SHOT && info.project.name === "phone") {
    await page.setViewportSize({ width: 390, height: 844 });
    await room.evaluate((el) => el.scrollIntoView({ block: "center" }));
    await page.screenshot({ path: `${SHOT}/proposal-room-390.png` });
  }
});
