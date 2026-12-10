import { expect, test, type Page } from "@playwright/test";
import { officeFigures, openAgenda, openPocket, openRow, showPlaces } from "./pocket";

// Screenshots of walking first (DEC-088, amended 2026-12-09) for review, at a
// phone's width (390 px, scale 2): Today's council business "Go" walking into
// the chamber's room, a person's "Go to them" opening their talk where they
// are, and a street's own List. Not a check (walk-first.spec.ts is): runs
// only with SHOTS=<dir>, on the phone project.

const dir = process.env.SHOTS;
test.skip(!dir, "screenshots only with SHOTS=<dir>");
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });

const start = async (page: Page, seed: string) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
};

async function settle(page: Page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined)));
  });
  await page.waitForTimeout(600);
}

test("Today's Go walks into the chamber's room, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(120_000);
  await start(page, "4242");
  const agenda = await openAgenda(page);
  await agenda.getByRole("button", { name: /^Vote and whip/ }).click();
  await expect(page.getByTestId("walking")).toBeVisible();
  await page.waitForTimeout(1200);
  await page.screenshot({ path: `${dir}/walk-first-today-go-walking-390.png` });
  await expect(page.locator("[data-testid='interior'][data-ready='1']")).toBeVisible({ timeout: 30_000 });
  await settle(page);
  await page.screenshot({ path: `${dir}/walk-first-today-go-room-390.png` });
});

test("a person's Go to them opens their talk where they are, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(120_000);
  await start(page, "7311");
  const pocket = await openPocket(page, "people");
  const head = pocket.getByTestId("notebook-key-figures").locator(":scope > h3 > button.rw-fold-head").first();
  if ((await head.getAttribute("aria-expanded")) !== "true") await head.click();
  const rows = officeFigures(pocket);
  const n = await rows.count();
  for (let i = 0; i < n; i++) {
    const row = rows.nth(i);
    await openRow(row);
    const go = row.getByRole("button", { name: /^Go to them: / });
    if ((await go.count()) === 0) continue;
    await go.scrollIntoViewIfNeeded();
    await settle(page);
    await page.screenshot({ path: `${dir}/walk-first-person-row-390.png` });
    await go.click();
    break;
  }
  await expect(page.getByRole("dialog", { name: /^Talking with / })).toBeVisible({ timeout: 20_000 });
  await settle(page);
  await page.screenshot({ path: `${dir}/walk-first-person-talk-390.png` });
});

test("a street's own List, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(120_000);
  await start(page, "4242");
  const pocket = await showPlaces(page);
  await pocket.getByTestId("spot-streets").last().click();
  const panel = page.getByTestId("place-panel");
  await expect(panel.getByTestId("you-are-here-panel")).toBeVisible({ timeout: 20_000 });
  await panel.getByRole("button", { name: "Close" }).first().click();
  await expect(panel).toHaveCount(0);
  await expect(page.getByTestId("town-street-list")).toBeVisible();
  await settle(page);
  await page.screenshot({ path: `${dir}/walk-first-street-list-390.png` });
  await page.getByTestId("town-street-list").click();
  await expect(panel.getByTestId("you-are-here-panel")).toBeVisible();
  await settle(page);
  await page.screenshot({ path: `${dir}/walk-first-street-list-open-390.png` });
});
