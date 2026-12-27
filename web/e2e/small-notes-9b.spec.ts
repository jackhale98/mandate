import { devices, type Browser, type Page, type TestInfo } from "@playwright/test";
import { expect, test } from "./csp";
import { pocketMenu, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";
import { passMoments } from "./midrun";

// Small notes 9 (docs/development/progress/2026-12-10-small-notes-9.md):
// - places read by their own names: two works of one kind in a town are not
//   both "Factory" (the Places tab, the town map's hotspots);
// - walking first: a draft's "Introduce" away from the floor reads "Go to …"
//   in the default mode and walks there; quick mode keeps "Introduce to council";
// - the night's recap names others' lobbying of the player's bill.
// Nothing here decides a line: names and recap lines are the engine's. On the
// phone project the game runs at 390 × 844 (iPhone 13, scale 2). The review
// screenshots are small-notes-9b-shots.spec.ts's.

async function pageFor(browser: Browser, page: Page, info: TestInfo): Promise<Page> {
  if (info.project.name !== "phone") return page;
  const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
  const ctx = await browser.newContext({ ...iphone, viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, baseURL: info.project.use.baseURL });
  return ctx.newPage();
}

async function begin(page: Page, seed: string, small = true) {
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  if (small) await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
}

test("two works of one kind read by their own names in Places and on the town map", async ({ browser, page: first }, info) => {
  test.setTimeout(240_000);
  const page = await pageFor(browser, first, info);
  await quickMode(page);
  await begin(page, "1", false);

  // Places: the town's works (unnamed, two of one kind in Westfield), each by its own name.
  const places = await showPlaces(page);
  const works = places.getByTestId("spot-factory");
  await expect(works.first()).toBeVisible();
  const names = (await works.locator(".spot-name").allTextContents()).map((t) => t.trim());
  expect(names.length, "the town has more than one works").toBeGreaterThan(1);
  expect(new Set(names).size, `distinct: ${names.join(" | ")}`).toBe(names.length);
  expect(names).not.toContain("Factory");

  // The town map: the same names on its hotspots.
  const pocket = page.getByTestId("pocket");
  if ((await pocket.count()) > 0) await pocket.getByRole("button", { name: "Close" }).first().click();
  await page.getByTestId("town-map-button").click();
  await expect(page.getByTestId("town-map-canvas")).toBeVisible();
  const spots = page.getByTestId("map-factory");
  await expect(spots.first()).toBeAttached();
  const onMap = await spots.evaluateAll((els) => els.map((e) => e.getAttribute("data-name") ?? ""));
  expect(new Set(onMap).size, `distinct on the map: ${onMap.join(" | ")}`).toBe(onMap.length);
  expect(onMap).not.toContain("Factory");
});

test("a draft's Introduce reads Go to the floor in the default mode, and Introduce in quick mode", async ({ browser, page: first }, info) => {
  test.setTimeout(300_000);
  const page = await pageFor(browser, first, info);
  await quickMode(page);
  await begin(page, seedFor("player_homes_bill_builds_early"));

  // Draft at the town hall (quick mode: its panel); the draft's own button reads as before.
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  const panel = page.getByTestId("place-panel");
  const catalog = panel.getByTestId("catalog");
  await catalog.getByRole("button", { name: /Affordable housing/ }).first().click();
  await catalog.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Draft created/);
  const bills = panel.getByTestId("bills");
  await expect(bills.getByTestId("bill-introduce")).toHaveText("Introduce to council");
  await expect(bills.getByTestId("bill-introduce-go-to")).toHaveCount(0);
  await panel.getByRole("button", { name: "Close" }).first().click();
  await expect(panel).toHaveCount(0);

  // The default mode: the town hall's panel, away from the floor, says where it is done.
  const menu = await pocketMenu(page);
  await menu.getByTestId("quick-mode").click();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("mandate.quickMode"))).toBe("0");
  await page.getByTestId("pocket").getByRole("button", { name: "Close" }).first().click();
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  const inRoom = page.locator("[data-testid='interior'][data-ready='1']");
  await expect(inRoom.or(panel).first()).toBeVisible({ timeout: 60_000 });
  if ((await panel.count()) === 0) await page.getByTestId("interior-list").click();
  await expect(panel).toBeVisible();
  const go = panel.getByTestId("bills").getByTestId("bill-introduce-go-to");
  await expect(go).toHaveText(/^🚶 Go to /);
  await expect(go).toHaveAccessibleName(/^Go to .+ and introduce the bill there$/);
  await expect(panel.getByTestId("bills").getByTestId("bill-introduce")).toHaveCount(0);
  await expect(panel.getByTestId("bills").getByTestId("bill-withdraw")).toHaveText("Withdraw");

  // It walks there and acts nothing: the draft is still a draft.
  await go.click();
  await expect(page.locator("[data-testid='interior'][data-ready='1'], [data-testid='place-panel']").first()).toBeVisible({ timeout: 60_000 });
  await expect(page.getByTestId("toast").filter({ hasText: /Bill introduced/ })).toHaveCount(0);
});

test("the night's recap names others' lobbying of the player's bill", async ({ browser, page: first }, info) => {
  test.setTimeout(600_000);
  const page = await pageFor(browser, first, info);
  await page.addInitScript(() => {
    try {
      localStorage.setItem("mandate.recapAfterTurn", "1");
    } catch {
      // Storage blocked: the default applies.
    }
  });
  await quickMode(page);
  await begin(page, seedFor("player_homes_bill_builds_early"));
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

  const sheet = page.getByTestId("recap");
  let seen = false;
  for (let t = 0; t < 4 && !seen; t++) {
    const passage = page.getByTestId("turn-passage");
    const before = await page.locator(".gamebar-date strong").textContent();
    await page.getByRole("button", { name: "End turn" }).click();
    await expect(passage).toHaveCount(1, { timeout: 10_000 });
    await passage.dispatchEvent("click", undefined, { timeout: 1_000 }).catch(() => undefined);
    await expect(passage).toHaveCount(0, { timeout: 60_000 });
    await expect(page.locator(".gamebar-date strong")).not.toHaveText(before ?? "", { timeout: 30_000 });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
    await page.waitForTimeout(400);
    await passMoments(page);
    if ((await sheet.count()) === 0) continue;
    const group = sheet.getByTestId("recap-group-lobby");
    seen = (await group.count()) > 0;
    if (!seen) {
      await sheet.getByTestId("recap-close").click();
      await expect(sheet).toHaveCount(0);
    }
  }
  expect(seen, "a recap named others' lobbying of the player's bill").toBe(true);
  const group = sheet.getByTestId("recap-group-lobby");
  await expect(group.getByRole("heading")).toHaveText("Lobbying");
  const lines = group.getByTestId("recap-item");
  expect(await lines.count()).toBeLessThanOrEqual(2);
  await expect(lines.first()).toContainText(/lobbied (a member|\d+ members) (for|against) your bill, Affordable housing/);
  await expect(sheet).not.toContainText(/⟦|\{\s*\$/);
});
