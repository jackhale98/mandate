import { expect, test } from "./csp";
import { quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";
import { useWideFont } from "./wide-font";

// F7 (M6_ENGINE_CONTRACTS §2.22): a law's support says how much the place
// needs what it answers, in the engine's line, under the support bars of the
// town hall's catalog; no raw key, and the line fits a phone. `NEED_SHOT=<path>`
// saves the 390 px view.
test.beforeEach(async ({ page }) => quickMode(page));
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 });

test("a law's support says how much the town needs it", async ({ page }) => {
  await useWideFont(page);
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("fresh_colleague_and_bill_before_council"));
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  const catalog = page.getByTestId("place-panel").getByTestId("catalog");
  await catalog.getByRole("button", { name: /Affordable housing/ }).first().click();

  const need = catalog.getByTestId("support-need").first();
  await expect(need).toBeVisible();
  await expect(need).toHaveAttribute("data-band", /^(low|some|pressing)$/);
  await expect(need).toHaveText(/(worry about the rent|see the point)/);
  const text = (await need.textContent()) ?? "";
  expect(text).not.toMatch(/⟦|\{\s*\$|need-|talk-/);

  const fits = await need.evaluate((el) => el.scrollWidth <= el.clientWidth + 1 && el.getBoundingClientRect().right <= window.innerWidth + 0.5);
  expect(fits).toBe(true);
  if (process.env.NEED_SHOT) {
    await need.evaluate((el) => el.scrollIntoView({ block: "center" }));
    await page.waitForTimeout(300);
    await page.screenshot({ path: process.env.NEED_SHOT });
  }
});
