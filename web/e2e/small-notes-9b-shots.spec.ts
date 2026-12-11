import { mkdirSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { openPocket, pocketMenu, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// Screenshots of small notes 9 for review, at a phone's width (390 px, scale
// 2): a town's two works in Places and on the town map, a draft's Introduce in
// the default mode, and a night's recap with others' lobbying. Not a check
// (small-notes-9b.spec.ts is): runs only with SHOTS=<dir>, on the phone
// project, and reads the same on a build from before the change (SHOTS_TAG
// names the files: sn9-<what>-<tag>.png).

const dir = process.env.SHOTS;
const tag = process.env.SHOTS_TAG ?? "after";
test.skip(!dir, "screenshots only with SHOTS=<dir>");
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });

async function shot(page: Page, name: string) {
  mkdirSync(dir as string, { recursive: true });
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  await page.waitForTimeout(600);
  await page.screenshot({ path: `${dir}/sn9-${name}-${tag}.png` });
}

async function begin(page: Page, seed: string, small = true) {
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  if (small) await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 60_000 });
}

async function draft(page: Page) {
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  const panel = page.getByTestId("place-panel");
  const catalog = panel.getByTestId("catalog");
  await catalog.getByRole("button", { name: /Affordable housing/ }).first().click();
  await catalog.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Draft created/);
  return panel;
}

test("a town's two works in Places and on the map, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(180_000);
  await quickMode(page);
  await begin(page, "1", false);
  const places = await showPlaces(page);
  const works = places.getByTestId("spot-factory");
  await works.nth(1).evaluate((el) => el.scrollIntoView({ block: "center" }));
  await shot(page, "places");
  const pocket = page.getByTestId("pocket");
  if ((await pocket.count()) > 0) await pocket.getByRole("button", { name: "Close" }).first().click();
  await page.getByTestId("town-map-button").click();
  await expect(page.getByTestId("town-map-canvas")).toBeVisible();
  await shot(page, "map");
});

test("a draft's Introduce in the default mode, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(180_000);
  await quickMode(page);
  await begin(page, seedFor("player_homes_bill_builds_early"));
  const panel = await draft(page);
  await panel.getByRole("button", { name: "Close" }).first().click();
  const menu = await pocketMenu(page);
  await menu.getByTestId("quick-mode").click();
  await page.getByTestId("pocket").getByRole("button", { name: "Close" }).first().click();
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  await expect(page.locator("[data-testid='interior'][data-ready='1'], [data-testid='place-panel']").first()).toBeVisible({ timeout: 60_000 });
  if ((await panel.count()) === 0) await page.getByTestId("interior-list").click();
  const card = panel.getByTestId("bills").locator(".bill-actions").first();
  await card.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await shot(page, "introduce");
});

test("a night's recap with others' lobbying, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(240_000);
  await page.addInitScript(() => localStorage.setItem("mandate.recapAfterTurn", "1"));
  await quickMode(page);
  await begin(page, seedFor("player_homes_bill_builds_early"));
  const panel = await draft(page);
  await panel.getByTestId("bills").getByRole("button", { name: "Introduce to council" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Bill introduced/);
  await panel.getByRole("button", { name: "Close" }).first().click();
  const passage = page.getByTestId("turn-passage");
  await page.getByRole("button", { name: "End turn" }).click();
  await expect(passage).toHaveCount(1, { timeout: 10_000 });
  await passage.dispatchEvent("click", undefined, { timeout: 1_000 }).catch(() => undefined);
  await expect(passage).toHaveCount(0, { timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await page.waitForTimeout(800);
  const sheet = page.getByTestId("recap");
  if ((await sheet.count()) === 0) {
    const pocket = await openPocket(page, "town");
    await pocket.getByTestId("notebook-recap").click();
  }
  await expect(sheet).toBeVisible({ timeout: 30_000 });
  await shot(page, "recap");
});
