import { expect, type Locator, type Page } from "@playwright/test";
import { test } from "./csp";
import { playTo } from "./midrun";
import { openFold, openPocket, openRow, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// Secrets (E9; ENGAGEMENT §5.4). Five turns in, the diner's first person,
// asked "Ask what they've heard", tells the player a secret
// (tests/seeds.json, `secret_told_at_the_diner`): the outcome says it, the
// menu never did. The Notebook's Town tab lists it under the town's talk;
// opened, it offers a dig at the engine's odds (and, once known, a tip to
// the press with the chance its subject learns who it was). A dig is a slot
// at the records, the paper's files or the union hall, where the place panel
// lists what can be dug into. No raw keys anywhere.
//
// With SHOTS=<dir> on the phone project it also writes the progress note's
// screenshots at 390 px.

const SHOTS = process.env.SHOTS;
if (SHOTS) test.use({ deviceScaleFactor: 2 });
const raw = /⟦|\{\s*\$|\b(secret|talk|tip|outcome|ui|lead)-[a-z_]+(-[a-z_]+)*\b/;

test.beforeEach(async ({ page }, info) => {
  await quickMode(page);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
});

async function shot(page: Page, name: string) {
  if (!SHOTS) return;
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${SHOTS}/${name}.png` });
}

async function noRaw(l: Locator) {
  const text = (await l.innerText()).replace(/\s+/g, " ");
  expect(text).not.toMatch(raw);
}

const box = (page: Page) => page.getByTestId("talk-panel");
const choiceIn = (row: Locator) => row.locator("button.dlg-choice");

/** Read the reply to the last choice to its end. */
async function readReply(page: Page) {
  const dlg = box(page);
  await expect(page.getByTestId("talk-reply-live")).not.toBeEmpty({ timeout: 15_000 });
  for (let i = 0; i < 12; i++) {
    const more = dlg.getByTestId("talk-continue");
    if ((await more.count()) === 0) break;
    await choiceIn(more).click();
    if ((await more.count()) > 0) await choiceIn(more).click();
  }
  await expect(dlg.getByTestId("talk-continue")).toHaveCount(0);
}

test("asked at the diner, someone tells a secret; the notebook offers a dig at its odds", async ({ page }, info) => {
  test.setTimeout(240_000);
  await page.goto("./");
  await page.getByText("Small", { exact: true }).click();
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("secret_told_at_the_diner"));
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await playTo(page, 6);

  // The diner's first person, asked what they've heard.
  const places = await showPlaces(page);
  await places.getByTestId("spot-diner").first().click();
  const panel = page.getByTestId("place-panel");
  await expect(panel.getByTestId("you-are-here-panel")).toBeVisible();
  await panel.getByTestId("people-here").getByTestId("talk-button").first().click();
  const dlg = box(page);
  await expect(dlg).toBeVisible();
  const ask = dlg.getByTestId("talk-topic-choice.secrets.ask");
  await expect(choiceIn(ask)).toHaveText(/Ask what they've heard/);
  await choiceIn(ask).click();
  await readReply(page);
  const outcome = dlg.getByTestId("talk-outcome");
  await expect(outcome).toHaveText(/A rumor from|told you/);
  await noRaw(dlg);
  if (info.project.name === "phone") await shot(page, "e9-told");
  for (let k = 0; k < 4 && (await dlg.count()) > 0; k++) await page.keyboard.press("Escape");
  await expect(dlg).toHaveCount(0);
  if ((await panel.count()) > 0) await panel.getByRole("button", { name: "Close" }).first().click();

  // The Town tab: the secret under the town's talk; opened, a dig at the engine's odds.
  const pocket = await openPocket(page, "town");
  const talk = pocket.getByTestId("notebook-town-talk");
  await openFold(talk);
  const row = talk.locator("[data-subject='secret']").first();
  await expect(row).toBeVisible();
  await openRow(row);
  const actions = row.getByTestId("secret-actions");
  await expect(actions).toBeVisible();
  const dig = actions.locator("[data-testid^='secret-dig-']").first();
  await expect(dig).toHaveText(/^Dig into it \(\d+%\)$/);
  await noRaw(row);
  await actions.scrollIntoViewIfNeeded();
  if (info.project.name === "phone") await shot(page, "e9-notebook");

  // Dug (quick mode: to the records first); the outcome says what came of it, with the odds.
  await dig.click();
  await expect(page.getByTestId("toast")).toHaveText(/found more|found nothing new/, { timeout: 30_000 });
  await noRaw(page.getByTestId("toast"));
  if (info.project.name === "phone") await shot(page, "e9-dug");
});
