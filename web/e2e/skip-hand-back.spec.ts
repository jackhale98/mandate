import { mkdirSync } from "node:fs";
import { devices, expect, test, type Page } from "@playwright/test";
import { pocketMenu } from "./pocket";

// Skip ahead hands back the player's choices (playtest of 2026-12-15): it
// stops before election night, every time, and the vote falls in the turn
// the player ends by hand. On the way it stops once for what the coming
// turn would settle without the player (a decision running out, a promise
// falling due, a vote on their own bill); Skip again lets it pass.
// `SKIP_SHOTS=<dir>` saves the stop (on the phone project at 390 × 844, 2x).

const SHOTS = process.env.SKIP_SHOTS;

const start = async (page: Page, seed: string) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
};

/** End a turn by hand: the night plays (and election night, if it is due, is returned). */
async function endTurn(page: Page): Promise<boolean> {
  const passage = page.getByTestId("turn-passage");
  await page.getByRole("button", { name: "End turn" }).click();
  await expect(passage).toHaveCount(1, { timeout: 10_000 });
  await passage.dispatchEvent("click", undefined, { timeout: 1_000 }).catch(() => undefined);
  await expect(passage).toHaveCount(0, { timeout: 60_000 });
  const night = page.getByTestId("election-night");
  await page.waitForTimeout(300);
  return (await night.count()) > 0;
}

test("Skip ahead stops before election night, and the player ends that turn", async ({ page: given, browser }, info) => {
  test.setTimeout(900_000);
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  let page = given;
  if (SHOTS && info.project.name === "phone") {
    const { defaultBrowserType: _b, ...iphone } = devices["iPhone 13"];
    const ctx = await browser.newContext({ ...iphone, viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, baseURL: info.project.use.baseURL });
    page = await ctx.newPage();
  }
  await start(page, "2027");
  await endTurn(page);
  const summary = page.getByTestId("skip-summary");
  const stops: string[] = [];
  let night = false;
  for (let i = 0; i < 40 && !night; i++) {
    await (await pocketMenu(page)).getByTestId("open-term-review").click();
    const review = page.getByTestId("term-review");
    await expect(review).toBeVisible();
    const target = review.getByTestId("skip-target-end_of_term");
    if ((await target.count()) === 0) {
      await review.getByRole("button", { name: "Close" }).click();
      expect(await endTurn(page), "a turn ended by hand before the skip's last stop held no election").toBe(false);
      continue;
    }
    await target.check();
    await review.getByTestId("skip-go").click();
    await expect(summary).toBeVisible({ timeout: 300_000 });
    // A skip never plays election night.
    await expect(page.getByTestId("election-night")).toHaveCount(0);
    const stop = summary.getByTestId("skip-stop");
    const why = (await stop.getAttribute("data-interrupt")) ?? (await stop.getAttribute("data-stop")) ?? "";
    stops.push(why);
    night = why === "hand_back.election_night";
    if (night) {
      await expect(stop).toContainText("Election night is at the end of this turn.");
      await expect(summary).not.toContainText(/⟦|\{\s*\$/);
      if (SHOTS) await page.screenshot({ path: `${SHOTS}/${info.project.name}-skip-stops-before-election-night.png` });
    }
    await summary.getByTestId("skip-summary-close").click();
    await expect(summary).toHaveCount(0);
  }
  expect(night, `stops: ${stops.join(", ")}`).toBe(true);
  // The turn the player ends holds the vote.
  expect(await endTurn(page)).toBe(true);
  await expect(page.getByTestId("election-night")).toBeVisible();
});
