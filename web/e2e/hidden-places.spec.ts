import { expect, test, type Page } from "@playwright/test";
import path from "node:path";
import { startRun } from "./midrun";
import { quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// Hidden places (M6 G2, DEC-090 D7): the town's works yard is hidden until
// the player learns of it. Before, neither the Places tab nor the town map
// lists it (the map draws a plain warehouse on its plot); a first visit to
// the union hall, whose steward shows the yard, makes it known, and both list
// it. Runs on desktop and phone. With HIDDEN_SHOTS=<dir>, the phone run saves
// the Places tab and the town map before and after (390 px, scale 2).

const SEED = seedFor("union_hall_shows_the_works_yard");
const dir = process.env.HIDDEN_SHOTS;
if (dir) test.use({ deviceScaleFactor: 2 });

async function settle(page: Page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined)));
  });
}

async function closePocket(page: Page) {
  const pocket = page.getByTestId("pocket");
  if ((await pocket.count()) > 0) await pocket.getByRole("button", { name: "Close" }).first().click();
  await expect(pocket).toHaveCount(0);
}

async function openMap(page: Page) {
  await page.getByTestId("town-map-button").click();
  await expect(page.getByTestId("town-map-overlay")).toBeVisible();
  await expect(page.getByTestId("town-map-canvas")).toBeVisible();
}

async function closeMap(page: Page) {
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("town-map-overlay")).toHaveCount(0);
}

async function shot(page: Page, phone: boolean, name: string) {
  if (!dir || !phone) return;
  await settle(page);
  await page.screenshot({ path: path.join(dir, `hidden-places-${name}.png`) });
}

test("a hidden works yard is left out until the union hall's steward shows it", async ({ page }, info) => {
  test.setTimeout(180_000);
  const phone = info.project.name === "phone";
  // The owner's iPhone width.
  if (phone) await page.setViewportSize({ width: 390, height: 844 });
  await quickMode(page);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await startRun(page, SEED, false);

  // Before: not in the Places tab, not on the map.
  let places = await showPlaces(page);
  await expect(places.getByTestId("spot-union_hall").first()).toBeVisible();
  await expect(places.getByTestId("spot-works_yard")).toHaveCount(0);
  await shot(page, phone, "places-before");
  await closePocket(page);
  await openMap(page);
  await expect(page.getByTestId("map-union_hall").first()).toBeAttached();
  await expect(page.getByTestId("map-works_yard")).toHaveCount(0);
  await shot(page, phone, "map-before");
  await closeMap(page);

  // The union hall: the steward shows the yard where the shifts meet.
  places = await showPlaces(page);
  const hall = places.getByTestId("spot-union_hall").first();
  await hall.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await hall.click();
  await expect(page.getByTestId("place-panel")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId("where")).toContainText("Union hall");
  const panel = page.getByTestId("place-panel");
  if (await panel.isVisible()) await panel.getByRole("button", { name: "Close" }).first().click();

  // After: listed in the Places tab, by its kind, and on the map.
  places = await showPlaces(page);
  const yard = places.getByTestId("spot-works_yard").first();
  await expect(yard).toBeVisible();
  await expect(yard).toContainText("Old factory yard");
  await yard.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await shot(page, phone, "places-after");
  await closePocket(page);
  await openMap(page);
  await expect(page.getByTestId("map-works_yard")).toHaveCount(1);
  await shot(page, phone, "map-after");
});
