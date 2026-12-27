import { expect, type Locator, type Page } from "@playwright/test";

// A run some turns in, played in the browser from a pinned seed: what the
// pocket's length budget and the arc sheet's test stand on until the
// mid-career run file (POCKET_REWORK §6.4 R3) exists. Small world; "Start
// with local knowledge" gives the player the town's people and worries, as a
// later career would. Every seed so far raises the budget round (a standing
// arc, A2) on turn 9: its estimates (a visit, a talk), then on turn 10 its
// positions (an ask, a decision, a talk).

export async function startRun(page: Page, seed: string, local = true) {
  await page.goto("./");
  if (local) await page.getByTestId("local-knowledge-toggle").check();
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
}

/** End turns until the bar shows turn `n`. */
export async function playTo(page: Page, n: number) {
  for (;;) {
    const sub = (await page.locator(".gamebar-sub").first().textContent()) ?? "";
    const turn = Number(/Turn (\d+)/.exec(sub)?.[1] ?? "0");
    if (turn >= n) return;
    if ((await page.getByTestId("pocket").count()) > 0) await page.getByTestId("pocket").getByRole("button", { name: "Close" }).first().click();
    await page.getByRole("button", { name: "End turn" }).click();
    await expect(page.locator(".gamebar-sub").first()).toContainText(`Turn ${turn + 1}`, { timeout: 30_000 });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  }
}

/**
 * End the turn and let its night pass. End turn is free again as soon as the
 * engine has answered, while the night between turns still plays (a second
 * press skips it, and shows first what waited for it); election night waits
 * for the night to end and then covers the screen. So a loop that ends turns
 * until election night must not press End turn again on the strength of the
 * button alone: this returns once the night has gone, when whatever waited
 * for it (election night) is open. A tap skips the rest of the night.
 */
export async function endTurnSettled(page: Page) {
  const endTurn = page.getByRole("button", { name: "End turn" });
  const epilogue = page.getByTestId("open-epilogue");
  const passage = page.getByTestId("turn-passage");
  await endTurn.click();
  await expect(endTurn.or(epilogue)).toBeEnabled({ timeout: 30_000 });
  // The engine has answered: a tap ends the night now (it may end on its own first, which is the same). Sent as
  // the event itself: a pointer click would first wait for the fading card to hold still.
  if ((await passage.count()) > 0) await passage.dispatchEvent("click", undefined, { timeout: 1_000 }).catch(() => undefined);
  await expect(passage).toHaveCount(0, { timeout: 30_000 });
}

/** Election night is on the screen: its count (the player on the ballot) or its results. Their wrapper has no box of its own to look for. */
export async function nightShown(page: Page) {
  const night = page.getByTestId("election-night");
  await expect(night.getByTestId("night-stage").or(night.getByTestId("night-results"))).toBeVisible();
}

/**
 * Election night to its results: someone on the ballot watches the count come in and hears what is said first
 * (DEC-121; its own spec, moments.spec.ts, reads all of it), which ✕ passes over.
 */
export async function nightResults(page: Page): Promise<Locator> {
  const night = page.getByTestId("election-night");
  await nightShown(page);
  if ((await night.getByTestId("night-stage").count()) > 0) await night.getByTestId("night-x").click();
  await expect(night.getByTestId("night-results")).toBeVisible();
  return night;
}

/** Past election night, its results left by the button at their end. */
export async function leaveNight(page: Page) {
  const night = await nightResults(page);
  await night.getByRole("button", { name: "Continue" }).last().click();
  await expect(night).toHaveCount(0);
}

/** What the night's big moments say (DEC-121) is passed over, to the recap behind them. */
export async function passMoments(page: Page) {
  const moment = page.getByTestId("moment");
  if ((await moment.count()) > 0) await moment.getByTestId("moment-x").click();
  await expect(moment).toHaveCount(0);
}
