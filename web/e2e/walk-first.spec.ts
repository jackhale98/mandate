import { expect, test, type Locator, type Page } from "@playwright/test";
import { officeFigures, openAgenda, openPocket, openRow, quickMode, showPlaces } from "./pocket";

// Walking first (DEC-088, amended 2026-12-09): the default way to play is the
// town. A menu informs and points somewhere: its "Go", "See it" or "Go to
// them" walks the player there (the action walk: brisk, skippable, the
// Walking card), goes in or stands them at the person, and the action is
// taken there. Quick mode (Settings) keeps the lists' own actions. On a phone
// and on a desktop. Rest, advertising and dipping into funds stay one tap
// anywhere (e2e/walk-then-result.spec.ts plays quick mode's acting walk).

const start = async (page: Page, seed: string) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
};

/** The first person in office the player is not with (their row offers "Go"), opened in place. */
async function someoneElsewhere(page: Page): Promise<{ row: Locator; name: string }> {
  const pocket = await openPocket(page, "people");
  const office = pocket.getByTestId("notebook-key-figures");
  const head = office.locator(":scope > h3 > button.rw-fold-head").first();
  if ((await head.getAttribute("aria-expanded")) !== "true") await head.click();
  const rows = officeFigures(pocket);
  await expect(rows.first()).toBeVisible();
  const n = await rows.count();
  for (let i = 0; i < n; i++) {
    const row = rows.nth(i);
    await openRow(row);
    const go = row.getByRole("button", { name: /^Go to them: / });
    if ((await go.count()) > 0) return { row, name: ((await go.getAttribute("aria-label")) ?? "").replace(/^Go to them: /, "") };
  }
  throw new Error("no one in office elsewhere");
}

const arrivedIn = (page: Page) => page.locator("[data-testid='interior'][data-ready='1'], [data-testid='place-panel']").first();

test("the default mode: a person's Go walks to them and the talk opens there; no talk from the list", async ({ page }) => {
  test.setTimeout(120_000);
  await start(page, "7311");
  const { row, name } = await someoneElsewhere(page);
  // Face to face: someone elsewhere has "Go to them", not a Talk from here.
  await expect(row.getByTestId("talk-button")).toHaveCount(0);
  await row.getByRole("button", { name: /^Go to them: / }).click();
  // The action walk (skippable), then the talk, at them: no "they're at …".
  await expect(page.getByTestId("walking")).toBeVisible();
  const talk = page.getByRole("dialog", { name: /^Talking with / });
  await expect(talk).toBeVisible({ timeout: 20_000 });
  await expect(page.getByTestId("walking")).toHaveCount(0);
  await expect(talk).toContainText(name.split(" ")[0] ?? name);
  await expect(page.getByTestId("talk-away")).toHaveCount(0);
  await expect(talk.locator("[data-testid^='talk-topic-'] button.dlg-choice:not([aria-disabled='true'])").first()).toBeVisible();
});

test("the default mode: the agenda points the way (Go to …, no remote act); council business walks into the chamber's room", async ({ page }) => {
  test.setTimeout(120_000);
  await start(page, "4242");
  let agenda = await openAgenda(page);
  await agenda.getByText("Hold a town hall", { exact: true }).first().click();
  // Away from where it is done: "Go to …" and nothing that acts from here.
  await expect(agenda.getByTestId("action-go-to")).toBeVisible();
  await expect(agenda.getByTestId("route")).toContainText("go there and do it there");
  await expect(agenda.getByRole("button", { name: "Go", exact: true })).toHaveCount(0);
  // Rest stays one tap anywhere (the list's Go acts, after a short walk home).
  await agenda.getByText("Rest", { exact: true }).first().click();
  await expect(agenda.getByTestId("action-go-to")).toHaveCount(0);
  await expect(agenda.getByRole("button", { name: /^(Go|Do it)$/ })).toBeVisible();

  // The vote's place: walked to, and into the chamber's room; voting is done there, from the bench.
  agenda = await openAgenda(page);
  await agenda.getByRole("button", { name: /^Vote and whip/ }).click();
  await expect(page.getByTestId("walking")).toBeVisible();
  const room = page.locator("[data-testid='interior'][data-ready='1']");
  await expect(room).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId("walking")).toHaveCount(0);
  await expect(page.getByTestId("place-panel")).toHaveCount(0);
  // Every action there stays reachable as a list (DEC-051): the room's List.
  await page.getByTestId("interior-list").click();
  await expect(page.getByTestId("place-panel").getByTestId("you-are-here-panel")).toBeVisible();
});

test("the default mode: a street walked to from the Places tab opens its list there, and its own List opens it again", async ({ page }) => {
  test.setTimeout(120_000);
  await start(page, "4242");
  const pocket = await showPlaces(page);
  const streets = pocket.getByTestId("spot-streets");
  // Somewhere else's streets (the last neighbourhood's), so there is a walk.
  const target = streets.last();
  const title = (await target.locator(".spot-name").textContent())?.trim() ?? "";
  await target.click();
  const panel = page.getByTestId("place-panel");
  await expect(panel.getByTestId("you-are-here-panel")).toBeVisible({ timeout: 20_000 });
  await expect(panel.locator("#place-title")).toContainText(title);
  await panel.getByRole("button", { name: "Close" }).first().click();
  await expect(panel).toHaveCount(0);
  // On the streets: their List, in place (as a room's).
  const list = page.getByTestId("town-street-list");
  await expect(list).toBeVisible();
  await expect(list).toHaveAccessibleName(/^List what you can do on /);
  await list.click();
  await expect(panel.getByTestId("you-are-here-panel")).toBeVisible();
  await expect(panel.locator("#place-title")).toContainText(title);
});

test("quick mode keeps the lists' actions: the agenda acts, People talk from the list, a place opens its panel at once", async ({ page }) => {
  test.setTimeout(120_000);
  await quickMode(page);
  await start(page, "7311");
  const agenda = await openAgenda(page);
  await agenda.getByText("Hold a town hall", { exact: true }).first().click();
  await expect(agenda.getByTestId("action-go-to")).toHaveCount(0);
  await expect(agenda.getByRole("button", { name: /^(Go|Do it)$/ })).toBeVisible();

  const { row } = await someoneElsewhere(page);
  await expect(row.getByTestId("talk-button")).toBeVisible();
  await row.getByTestId("talk-button").click();
  const talk = page.getByRole("dialog", { name: /^Talking with / });
  await expect(talk).toBeVisible();
  // Lobbying and talk from afar are quick mode's: the topics are listed here, and "Go to …" moves at once.
  await expect(page.getByTestId("talk-topics")).toBeVisible();
  await page.keyboard.press("Escape");
  for (let i = 0; i < 3 && (await page.getByTestId("talk-panel").count()) > 0; i++) await page.keyboard.press("Escape");

  // A place from the Places tab: its panel at once, no walk.
  const pocket = await showPlaces(page);
  await pocket.getByTestId("spot-streets").last().click();
  await expect(page.getByTestId("place-panel")).toBeVisible();
  await expect(page.getByTestId("walking")).toHaveCount(0);
  await expect(page.getByTestId("interior")).toHaveCount(0);
  await expect(arrivedIn(page)).toBeVisible();
});
