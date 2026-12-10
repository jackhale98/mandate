import { expect, test } from "@playwright/test";
import { openAgenda, quickMode } from "./pocket";

// An action chosen from the pocket somewhere else walks the player there first; what happened
// shows only once they have arrived (owner report: fundraising's result appeared before the
// player finished walking). The engine resolves the action at once; the UI holds the outcome.
// (Fundraising is now a conversation, DEC-114 B5; the town hall meeting is a scene.)
// Walking first (DEC-088, amended 2026-12-09): in the default mode the agenda's "Go to …" walks
// there and opens the place, and nothing is done on arrival; quick mode keeps acting from the list,
// with the result after the walk.

interface StreetProbe {
  __townStreet?: { view: { scene: { playerMoving: boolean } } } | null;
}

const moving = (page: import("@playwright/test").Page) => page.evaluate(() => (window as unknown as StreetProbe).__townStreet?.view.scene.playerMoving ?? false);

async function start(page: import("@playwright/test").Page) {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill("4242");
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
}

test("the default mode: the agenda's Go walks to where it is done and opens it, and does nothing on arrival", async ({ page }, info) => {
  test.skip(info.project.name !== "desktop", "one profile is enough (walk-first.spec.ts plays both)");
  await start(page);
  const agenda = await openAgenda(page);
  await agenda.getByText("Hold a town hall", { exact: true }).first().click();
  const go = agenda.getByTestId("action-go-to");
  await expect(go).toHaveText(/^.*Go to /);
  await go.click();

  // On the way: the brisk walk (the skippable card), and no result.
  await expect(page.getByTestId("walking")).toBeVisible();
  await expect.poll(() => moving(page)).toBe(true);
  // Arrived: in the room, or the place's panel; nothing was done.
  await expect(page.locator("[data-testid='interior'], [data-testid='place-panel']").first()).toBeVisible({ timeout: 20_000 });
  await expect(page.getByTestId("walking")).toHaveCount(0);
  await expect(page.getByTestId("toast")).toHaveCount(0);
});

test("quick mode: an action from the pocket shows its result only after the walk to where it happens", async ({ page }, info) => {
  test.skip(info.project.name !== "desktop", "one profile is enough");
  await quickMode(page);
  await start(page);

  const agenda = await openAgenda(page);
  await agenda.getByText("Hold a town hall", { exact: true }).first().click();
  await agenda.getByRole("button", { name: "Go" }).click();

  // On the way: walking, and no result yet. (The meeting is an exchange scene since
  // EXCHANGE_SCENES §17: its result is the scene itself, not a toast.)
  await expect.poll(() => moving(page)).toBe(true);
  await expect(page.getByTestId("toast")).toHaveCount(0);
  await expect(page.getByTestId("scene")).toHaveCount(0);
  // Arrived: the meeting opens, and the player is no longer walking.
  await expect(page.getByTestId("scene")).toHaveAttribute("data-phase", "under_way", { timeout: 20_000 });
  expect(await moving(page)).toBe(false);
});
