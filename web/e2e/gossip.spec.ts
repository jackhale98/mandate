import { expect, type Locator, type Page } from "@playwright/test";
import { test } from "./csp";
import { openFold, openPeople, openPocket, openRow, officeFigures, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// Passing on gossip (FALLIBLE_ANSWERS §5, the last row). In a conversation
// the gossip the player could repeat waits behind one row, "Pass on what you
// heard…", which opens the pieces: each names the person and the fact, how
// sure the player is and the chance the person hears it came from them, and
// never a number for the truth. Choosing one gives the listener's answer and
// an outcome. Played on the key figures the Notebook lists at the start, each
// asked "What's on your mind?" twice in turn until the next has gossip to hear
// (tests/seeds.json, `gossip_to_pass_on`). No raw keys anywhere.
//
// With SHOTS=<dir> on the phone project it also writes the progress note's
// screenshots at 390 px: the gossip step, and the broker argument in a
// lobbying conversation (a start with local knowledge: the player believes
// someone runs things; a grants bill, and the argument is found by trying the
// chamber's members).

const SHOTS = process.env.SHOTS;
// The screenshots at the owner's phone's width, scale 2.
if (SHOTS) test.use({ deviceScaleFactor: 2 });
const raw = /⟦|\{\s*\$|\b(gossip|talk|lobby|outcome|ui)-[a-z_]+(-[a-z_]+)*\b/;

test.beforeEach(async ({ page }, info) => {
  await quickMode(page);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
});

const start = async (page: Page, seed: string, local = false, small = false) => {
  await page.goto("./");
  // The seed requirements are small worlds.
  if (small) await page.getByText("Small", { exact: true }).click();
  if (local) await page.getByTestId("local-knowledge-toggle").check();
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
};

const box = (page: Page) => page.getByTestId("talk-panel");
const choiceIn = (row: Locator) => row.locator("button.dlg-choice");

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

/** Open a conversation with someone the Notebook lists (by id), going to them first if they are elsewhere. */
async function talkTo(page: Page, id: string) {
  // After a conversation the Notebook marks what was learned as seen: Talk is
  // briefly busy and the lists re-sort (who matters now, who is here), so the
  // row can be replaced under the click. Open and click again until it lands.
  await expect(async () => {
    const pocket = await openPocket(page, "people");
    for (const fold of await pocket.locator(".rw-fold").all()) {
      if ((await fold.locator(":scope > h3 > button.rw-fold-head").count()) > 0) await openFold(fold);
    }
    const row = pocket.locator(`[data-testid='notebook-person'][data-person='${id}']`).first();
    await row.scrollIntoViewIfNeeded();
    await openRow(row);
    await row.getByTestId("talk-button").first().click({ timeout: 3_000 });
  }).toPass({ timeout: 30_000 });
  const dlg = box(page);
  await expect(dlg).toBeVisible();
  const go = dlg.getByTestId("talk-go");
  if ((await go.count()) > 0) {
    await choiceIn(go).click();
    await expect(dlg.getByTestId("talk-away")).toHaveCount(0);
  }
  return dlg;
}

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
  await page.getByTestId("talk-bubble").click();
}

async function goodbye(page: Page) {
  await choiceIn(box(page).getByTestId("talk-goodbye")).click();
  await expect(box(page)).toHaveCount(0);
}

test("gossip heard from one key figure can be passed on to the next: one row, the pieces with the word and the chance, then an outcome", async ({ page }, info) => {
  test.setTimeout(180_000);
  await start(page, seedFor("gossip_to_pass_on"), false, true);
  const pocket = await openPeople(page);
  const ids: string[] = [];
  for (const row of await officeFigures(pocket).all()) ids.push((await row.getAttribute("data-person")) ?? "");
  expect(ids.length).toBeGreaterThan(1);
  let found = false;
  for (let i = 0; i + 1 < Math.min(ids.length, 4) && !found; i++) {
    const dlg = await talkTo(page, ids[i]);
    // Asked twice: a worry or an ask of theirs comes first.
    for (let k = 0; k < 2; k++) {
      await choiceIn(dlg.getByTestId("talk-topic-topic.open")).click();
      await readReply(page);
    }
    await goodbye(page);
    const next = await talkTo(page, ids[i + 1]);
    found = (await next.getByTestId("talk-gossip-open").count()) > 0;
    if (!found) await goodbye(page);
  }
  expect(found, "a key figure has gossip to hear").toBe(true);

  const dlg = box(page);
  await choiceIn(dlg.getByTestId("talk-gossip-open")).click();
  const list = dlg.getByTestId("talk-gossip");
  await expect(list).toBeVisible();
  const piece = list.getByTestId("talk-gossip-piece").first();
  await expect(piece).toBeVisible();
  // How sure the player is, and the chance the person hears it came from them; no odds of success.
  await expect(piece.getByTestId("talk-costs")).toContainText(/chance .+ hears it came from you/);
  await expect(piece.getByTestId("talk-odds")).toHaveCount(0);
  await noRaw(dlg);
  if (info.project.name === "phone") await shot(page, "fa6-gossip");
  // Back to the topics and in again; then pass it on.
  await dlg.getByTestId("talk-back").click();
  await expect(dlg.getByTestId("talk-topics")).toBeVisible();
  await choiceIn(dlg.getByTestId("talk-gossip-open")).click();
  await choiceIn(dlg.getByTestId("talk-gossip").getByTestId("talk-gossip-piece").first()).click();
  await readReply(page);
  await expect(dlg.getByTestId("talk-outcome")).not.toBeEmpty();
  await noRaw(dlg);
  if (info.project.name === "phone") await shot(page, "fa6-gossip-outcome");
});

test("the broker argument, as the player believes it, at 390 px", async ({ page }, info) => {
  test.skip(!SHOTS || info.project.name !== "phone", "screenshots only with SHOTS=<dir>, on the phone");
  test.setTimeout(600_000);
  // Small business grants: a bill whose effect on the believed broker's stake the player can see (31337 and 4242: probed).
  const seeds = (process.env.SHOT_SEED ?? "31337,4242").split(",");
  for (const seed of seeds) {
    await start(page, seed, true);
    await showPlaces(page);
    await page.getByTestId("spot-town_hall").click();
    const panel = page.getByTestId("place-panel");
    await expect(panel.getByTestId("you-are-here-panel")).toBeVisible();
    const catalog = panel.getByTestId("catalog");
    await catalog.getByRole("button", { name: /Small business grants/ }).first().click();
    await catalog.getByRole("button", { name: "Create draft" }).click();
    await expect(page.getByTestId("toast")).toHaveText(/Draft created/);
    await panel.getByTestId("bills").getByRole("button", { name: "Introduce to council" }).click();
    await expect(page.getByTestId("where-place")).toHaveText("Council chamber", { timeout: 30_000 });
    const whip = panel.getByTestId("whip");
    const talks = whip.getByTestId("whip-talk");
    const n = await talks.count();
    for (let i = 0; i < n; i++) {
      await talks.nth(i).click();
      const dlg = box(page);
      await expect(dlg).toBeVisible();
      const broker = dlg.getByTestId("talk-arguments").getByTestId("talk-argument").filter({ hasText: /wants it too/ });
      if ((await broker.count()) > 0) {
        await expect(broker.first().getByTestId("talk-costs")).toContainText(/runs things|says so|agree|seen/);
        await noRaw(dlg);
        await broker.first().scrollIntoViewIfNeeded();
        await shot(page, "fa6-broker");
        return;
      }
      for (let k = 0; k < 4 && (await dlg.count()) > 0; k++) await page.keyboard.press("Escape");
      await expect(dlg).toHaveCount(0);
    }
  }
  throw new Error("no member offered the broker argument in the seeds tried (SHOT_SEED=a,b,…)");
});
