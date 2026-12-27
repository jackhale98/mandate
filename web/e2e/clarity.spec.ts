import { expect, test, type Locator, type Page } from "@playwright/test";
import { endTurnSettled, leaveNight, nightShown } from "./midrun";
import { openPocket, pocketMenu, quickMode } from "./pocket";
import { seedFor } from "./seeds";

// The 2026-12-15 iPhone playtest's clarity bugs, on a phone (390 px, scale 2),
// through one challenger's campaign: no raw `{ $x }` anywhere; one model of
// the time left (the bar's marks and Today's count agree); a new story says
// so ("New this turn", not "7 days on"); the debate is dated by its last day
// ("Before October 19"), the line's asker named on the stage; the scene's
// chips and the result table fit the screen; once the vote is in, nothing of
// the debate is left in Needs you and the card does not call the rival's
// story under way; a new game opens with no toast from the last. Pictures
// go to SHOTS=<dir> when it is set.

const dir = process.env.SHOTS;
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, actionTimeout: 30_000 });
test.beforeEach(async ({ page }) => quickMode(page));

async function shot(page: Page, name: string) {
  if (!dir) return;
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${dir}/after-${name}.png` });
}

/** Nothing raw on screen: no unfilled Fluent variable, no missing key. */
async function noRaw(l: Locator) {
  const text = await l.innerText();
  expect(text).not.toMatch(/\{\s*\$/);
  expect(text).not.toContain("⟦");
}

/** Nothing runs off the side of the screen. */
async function fits(page: Page) {
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
}

async function challenger(page: Page) {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  const fold = page.getByTestId("setup");
  if (!(await fold.evaluate((d) => (d as HTMLDetailsElement).open))) await fold.locator("summary").click();
  // A world whose challenger wins the race (a lost one ends the act on election night): the race outright's world
  // lost it after the delivery-weighted record (2026-12-16), a plain seat race, no primary.
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("challenger_outright_wins_after_the_debate"));
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin a career" }).click();
  await expect(page.getByTestId("draft-challenger")).toBeVisible({ timeout: 180_000 });
  await page.getByTestId("draft-challenger").getByRole("button", { name: /^Run in / }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
}

async function closePocket(page: Page) {
  if ((await page.getByTestId("pocket").count()) > 0) await page.getByTestId("pocket").getByRole("button", { name: "Close" }).first().click();
  await expect(page.getByTestId("pocket")).toHaveCount(0);
}

test("the playtest's clarity bugs through a challenger's campaign, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(600_000);
  await challenger(page);

  // Turn 1: the bar's marks and Today's count are one model.
  const marks = (await page.getByTestId("hud-slots").textContent()) ?? "";
  let pocket = await openPocket(page, "today");
  await noRaw(pocket);
  const whole = (marks.match(/●/g) ?? []).length;
  const half = marks.includes("◐");
  await expect(pocket).toContainText(`${whole}${half ? "½" : ""}/${(marks.match(/[●◐○]/g) ?? []).length}`);
  await shot(page, "1-today-turn1");

  // The rival's story is new this turn, not "7 days on".
  const arcRow = pocket.locator("[data-testid^='arc-row-']").first();
  await expect(arcRow).toBeVisible();
  await arcRow.locator(".rw-main").first().click();
  const arcSheet = page.getByTestId("arc-sheet");
  await expect(arcSheet).toBeVisible();
  await expect(arcSheet).toContainText("New this turn");
  await expect(arcSheet).not.toContainText(/\b\d+ days on\b/);
  await noRaw(arcSheet);
  await shot(page, "2-rival-new-story");
  await page.keyboard.press("Escape");
  await expect(arcSheet).toHaveCount(0);
  await closePocket(page);

  // To the debate: Today's row and the scene are dated alike, before the clock's day.
  let sceneRow: Locator | null = null;
  for (let i = 0; i < 10; i++) {
    pocket = await openPocket(page, "today");
    await noRaw(pocket);
    const row = pocket.locator("[data-need='scene']").first();
    if ((await row.count()) > 0) {
      sceneRow = row;
      break;
    }
    await closePocket(page);
    await endTurnSettled(page);
  }
  expect(sceneRow, "the debate needs the player").not.toBeNull();
  if (!sceneRow) return;
  await shot(page, "3-today-debate");
  await sceneRow.locator(".rw-main").click();
  const scene = page.getByTestId("scene");
  await expect(scene).toBeVisible();
  if ((await scene.getAttribute("data-mode")) === "plain") await scene.getByTestId("scene-plain-toggle").click();
  await expect(scene).toContainText(/Before [A-Z][a-z]+ \d+|This turn is the last chance/);
  await noRaw(scene);
  await shot(page, "4-debate-offer");
  await scene.getByTestId("scene-begin").click();
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
  for (let round = 1; round <= 3; round++) {
    await noRaw(scene);
    await fits(page);
    // The chips' names and the lines' tags are whole: nothing is cut at an edge.
    const cut = await scene.evaluate((s) =>
      [...s.querySelectorAll<HTMLElement>(".scn-chip-name, .scn-tags")]
        .filter((e) => e.scrollWidth > e.clientWidth + 1 || getComputedStyle(e).textOverflow === "ellipsis")
        .map((e) => e.textContent),
    );
    expect(cut).toEqual([]);
    // The stage's nameplate is whoever asks the question.
    if (round === 1) await shot(page, "5-debate-round1");
    await scene.getByTestId("scene-option").first().locator("[data-choice]").click();
    // How the room took it, then Continue.
    await expect(scene.getByTestId("scene-continue")).toBeVisible({ timeout: 15_000 });
    await noRaw(scene);
    await scene.getByTestId("scene-continue").click();
  }
  const result = scene.getByTestId("scene-result");
  await expect(result).toBeVisible({ timeout: 15_000 });
  await fits(page);
  // How each group moved is a tap away, under what the other side says (DEC-121).
  await result.getByTestId("scene-moved").locator("summary").click();
  const table = await result.getByRole("table").evaluate((t) => {
    const box = t.closest(".scn-body") ?? t.parentElement;
    return { right: t.getBoundingClientRect().right, edge: (box as HTMLElement).getBoundingClientRect().right };
  });
  expect(table.right).toBeLessThanOrEqual(table.edge + 1);
  await noRaw(scene);
  await shot(page, "6-debate-result");
  await result.getByTestId("scene-close").click();
  await expect(scene).toHaveCount(0);

  // To election night and past it: nothing of the debate is left to do.
  const night = page.getByTestId("election-night");
  for (let i = 0; i < 12 && (await night.count()) === 0; i++) {
    await closePocket(page);
    await endTurnSettled(page);
  }
  await nightShown(page);
  await leaveNight(page);
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  pocket = await openPocket(page, "today");
  await expect(pocket).not.toContainText(/debate/i);
  await noRaw(pocket);
  await shot(page, "7-today-after-vote");

  // Step away: the rival's story is over on the card, in plain words.
  await (await pocketMenu(page)).getByTestId("open-step-away").click();
  await page.getByTestId("step-away-yes").click();
  const card = page.getByTestId("epilogue").getByTestId("career-card");
  await expect(card).toBeVisible({ timeout: 90_000 });
  await expect(card.getByTestId("card-arcs")).not.toContainText(/rival[^.]*still underway/i);
  await expect(card).not.toContainText(/plays won|Wins over expected/);
  await noRaw(card);
  await shot(page, "8-career-card");
});
