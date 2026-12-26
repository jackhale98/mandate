import { expect, test } from "./csp";
import type { Page } from "@playwright/test";
import { pocketMenu } from "./pocket";

// Audit of 2026-12-23: two tabs on one run, a device that refuses to store the
// save, and a chunk that does not load. None may lose the newer save, trap the
// player or blank the page.

const begin = async (page: Page, seed: string) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
};
const open = async (page: Page) => {
  // A new game shows its town a moment before its first save is stored, and the menu lists the runs once, as it
  // opens: on a slow machine a second tab can be ahead of the save, so open the menu until the run is there.
  const go = page.getByRole("button", { name: "Continue" }).first();
  await expect(async () => {
    await page.goto("./");
    await expect(go).toBeVisible({ timeout: 5_000 });
  }).toPass({ timeout: 60_000 });
  await go.click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
};
const endTurn = async (page: Page, turn: number) => {
  await page.getByRole("button", { name: "End turn" }).click();
  await expect(page.getByText(`Turn ${turn}`)).toBeVisible();
};

test("a tab left behind never overwrites the run another tab played on", async ({ page, context }) => {
  test.setTimeout(120_000);
  await begin(page, "5151");
  const behind = await context.newPage();
  await open(behind);
  await endTurn(page, 1);
  await endTurn(page, 2);
  await behind.getByRole("button", { name: "End turn" }).click();
  const told = behind.getByTestId("save-elsewhere");
  await expect(told).toBeVisible();
  await told.getByTestId("save-open-latest").click();
  await expect(told).toBeHidden();
  await expect(behind.getByText("Turn 2")).toBeVisible();
});

test("a save the device refuses: play goes on, a copy can be kept, and leaving asks", async ({ page }) => {
  test.setTimeout(120_000);
  await page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, "canShare", { value: undefined, configurable: true });
    const put = IDBObjectStore.prototype.put;
    IDBObjectStore.prototype.put = function (...args: Parameters<typeof put>) {
      if (this.name === "runs" && (window as { full?: boolean }).full) throw new DOMException("The quota has been exceeded.", "QuotaExceededError");
      return put.apply(this, args);
    };
  });
  await begin(page, "5151");
  await page.evaluate(() => Object.assign(window, { full: true }));
  await endTurn(page, 1);
  const bar = page.getByTestId("save-failed");
  await expect(bar).toBeVisible();
  // The game's controls stay on the screen, and work.
  await expect(page.getByRole("button", { name: "End turn" })).toBeInViewport({ ratio: 1 });
  await endTurn(page, 2);
  const file = page.waitForEvent("download");
  await bar.getByTestId("save-copy").click();
  expect((await file).suggestedFilename()).toMatch(/\.mandate$/);
  await bar.getByRole("button", { name: "Dismiss" }).click();
  await (await pocketMenu(page)).getByRole("button", { name: "Save & quit" }).click();
  const asks = page.getByTestId("save-quitting");
  await expect(asks).toBeVisible();
  // Room again: trying once more saves it all.
  await page.evaluate(() => Object.assign(window, { full: false }));
  await asks.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByTestId("run-row").first()).toContainText("Turn 2");
});

test.describe("a street that does not load", () => {
  test.use({ serviceWorkers: "block" });
  test("leaves the rest of the game", async ({ page }) => {
    await page.route(/TownStreet.*\.js/, (r) => r.abort());
    await begin(page, "5151");
    await expect(page.getByTestId("fault")).toBeVisible();
    await expect(page.getByRole("button", { name: "Reload" })).toBeVisible();
    await endTurn(page, 1);
  });
});
