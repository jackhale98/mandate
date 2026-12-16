import { expect, test } from "./csp";
import type { Locator, Page } from "@playwright/test";
import { pocketMenu, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// "Why?" left (M6 note 24): a law already decided, a skip summary's
// disaster, closure or election, and a story-so-far line each open the
// panel on their event. Desktop and phone; on the phone at 375 px nothing
// new runs off the screen. MANDATE_CAPTURE=<dir> saves screenshots
// (375×812, deviceScaleFactor 2) of each entry point and its panel.

// This spec opens places' panels (the Places tab): quick mode (otherwise a place with a room is walked into, M6 note 6).
test.beforeEach(async ({ page }, info) => {
  await quickMode(page);
  if (info.project.name === "phone") await page.setViewportSize({ width: 375, height: 812 });
});

test.use({ deviceScaleFactor: 2 });

const capture = process.env.MANDATE_CAPTURE;

const start = async (page: Page, seed: string) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
};

const endTurn = async (page: Page) => {
  const before = await page.locator(".gamebar-date strong").textContent();
  await page.getByRole("button", { name: "End turn" }).click();
  await expect(page.locator(".gamebar-date strong")).not.toHaveText(before ?? "", { timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.getByTestId("turn-passage")).toHaveCount(0, { timeout: 30_000 });
};

/** Text a player must never be shown: a missing key, a raw key, an unfilled argument. */
const RAW = /⟦|why-|ui-|event-|decided-|skip-item-|\{\s*\$/;

/** An arc's "A matter has opened …" in an open panel, photographed once (MANDATE_CAPTURE). */
async function captureMatterOpened(page: Page, panel: Locator, name: string) {
  const opened = panel.getByTestId("why-step").filter({ hasText: "A matter has opened" }).first();
  if (!capture || (await opened.count()) === 0) return;
  await opened.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${capture}/${name}.png` });
}

/** Nothing in `el` reaches past the viewport's width, and the page does not scroll sideways. */
async function expectFits(page: Page, el: Locator) {
  const width = page.viewportSize()?.width ?? 0;
  // Measured at rest: no animation running on `el`, inside it, or on what holds it (the sheet it is in slides
  // in from the side on a desktop; measured mid-slide its rows were off the left edge, 2026-12-16).
  await expect
    .poll(() =>
      el.evaluate((n) => {
        const holders: Element[] = [];
        for (let p = n.parentElement; p; p = p.parentElement) holders.push(p);
        return [...n.getAnimations({ subtree: true }), ...holders.flatMap((p) => p.getAnimations())].filter((a) => a.playState === "running" && a.effect?.getComputedTiming().iterations !== Infinity).length;
      }),
    )
    .toBe(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  const out = await el.evaluate((root, w) => {
    const bad: string[] = [];
    for (const n of [root, ...root.querySelectorAll<HTMLElement>("*")]) {
      const r = n.getBoundingClientRect();
      if (r.width === 0) continue;
      if (r.left < -0.5 || r.right > w + 0.5) bad.push(`${String(n.className) || n.tagName} ${Math.round(r.left)}..${Math.round(r.right)}`);
    }
    return bad;
  }, width);
  expect(out).toEqual([]);
}

/** Tap a row's "Why?" and read the panel: the first step is that event's own line.
 * `raw`: what the panel must not show (a story's chain may pass an arc's
 * "A matter has opened …", whose title names a plant whose name names its
 * works: since E5 the line carries its first stage's facts and the
 * translator renders keys to any depth, so it is held to `RAW` too). */
async function openWhy(page: Page, row: Locator, first: RegExp | null, raw: RegExp = RAW) {
  const why = row.getByTestId("why-button");
  await why.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await expect(why).toHaveText("Why?");
  await why.click();
  const panel = page.getByTestId("why-panel");
  await expect(panel).toBeVisible();
  const steps = panel.getByTestId("why-step");
  await expect(steps.first()).toBeVisible();
  if (first) await expect(steps.first().locator(".why-text")).toHaveText(first);
  expect((await panel.innerText()).trim()).not.toMatch(raw);
  if (first) expect((await steps.first().innerText()).trim()).not.toMatch(RAW);
  await expectFits(page, panel);
  return panel;
}

test("a law already decided shows its Why? in the chamber", async ({ page }, info) => {
  test.setTimeout(180_000);
  await start(page, seedFor("chamber_decides_a_law_early"));
  const panel = page.getByTestId("place-panel");
  const decided = panel.getByTestId("decided-lately");
  for (let turn = 0; turn < 4; turn++) {
    await endTurn(page);
    await showPlaces(page);
    await page.getByTestId("spot-council_chamber").first().click();
    await expect(page.getByTestId("where-place")).toHaveText("Council chamber", { timeout: 30_000 });
    await expect(decided).toBeVisible();
    if ((await decided.getByTestId("decided-bill").count()) > 0) break;
    await panel.getByRole("button", { name: "Close" }).first().click();
    await expect(panel).toHaveCount(0);
  }
  const row = decided.getByTestId("decided-bill").first();
  await expect(row).toHaveText(/(Passed|Voted down) \d+–\d+/);
  expect((await decided.innerText()).trim()).not.toMatch(RAW);
  await row.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await expectFits(page, decided);
  if (capture) await page.screenshot({ path: `${capture}/why-left-chamber-${info.project.name}.png` });
  const why = await openWhy(page, row, /passed the .* bill|voted down the .* bill|overrode .* veto|vetoed/);
  // Behind the vote: the bill coming before the body.
  await expect(why.getByTestId("why-chain")).toContainText(/A new bill in /);
  if (capture) await page.screenshot({ path: `${capture}/why-left-chamber-panel-${info.project.name}.png` });
  await page.keyboard.press("Escape");
  await expect(why).toHaveCount(0);
  await expect(decided).toBeVisible();
});

test("a skip summary's disaster, closure or election opens Why? on that event", async ({ page }, info) => {
  test.setTimeout(300_000);
  await start(page, seedFor("skip_names_a_disaster_closure_or_election"));
  await endTurn(page);
  const summary = page.getByTestId("skip-summary");
  // The lines the summary now keeps the event of (each `li` carries its text key).
  const line = summary.getByTestId("skip-items").locator('li[data-key^="skip-item-election-"], li[data-key="skip-item-disaster"], li[data-key="skip-item-plant-closure"]');
  // Skip to the next session, again at each stop (an interrupt), until the summary reports one.
  for (let round = 0; round < 6; round++) {
    await (await pocketMenu(page)).getByTestId("open-term-review").click();
    const review = page.getByTestId("term-review");
    await expect(review).toBeVisible();
    const target = review.getByTestId("skip-target-next_session");
    if ((await target.count()) === 0) {
      await review.getByRole("button", { name: "Close" }).click();
      await endTurn(page);
      continue;
    }
    await target.check();
    await review.getByTestId("skip-go").click();
    await expect(summary).toBeVisible({ timeout: 90_000 });
    if ((await line.count()) > 0) break;
    await summary.getByTestId("skip-summary-close").click();
    await expect(summary).toHaveCount(0);
  }
  const row = line.first();
  await expect(row).toBeVisible();
  expect((await summary.innerText()).trim()).not.toMatch(RAW);
  await row.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await expectFits(page, summary);
  if (capture) await page.screenshot({ path: `${capture}/why-left-skip-${info.project.name}.png` });
  const why = await openWhy(page, row, null);
  // The panel reads that event: a disaster names its shock, a closure what weighed on it, a race the part nobody controls.
  await expect(why.getByTestId("why-root").first()).toBeVisible();
  if (capture) await page.screenshot({ path: `${capture}/why-left-skip-panel-${info.project.name}.png` });
  await page.keyboard.press("Escape");
  await expect(why).toHaveCount(0);
  await expect(summary).toBeVisible();
});

test("a story-so-far line and a storyline stage open Why?", async ({ page }, info) => {
  test.setTimeout(180_000);
  await start(page, seedFor("chamber_decides_a_law_early"));
  for (let turn = 0; turn < 3; turn++) await endTurn(page);
  await (await pocketMenu(page)).getByTestId("open-story").click();
  const story = page.getByTestId("story-sheet");
  await expect(story).toBeVisible();
  const entry = story.getByTestId("story-entry").filter({ has: page.getByTestId("why-button") }).first();
  await expect(entry).toBeVisible();
  expect((await story.innerText()).trim()).not.toMatch(RAW);
  await expectFits(page, story);
  if (capture) await page.screenshot({ path: `${capture}/why-left-story-${info.project.name}.png` });
  // The line's own sentence heads the chain.
  const text = ((await entry.locator("span").first().innerText()) ?? "").trim();
  const why = await openWhy(page, entry, new RegExp(`^${text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`));
  if (capture) await page.screenshot({ path: `${capture}/why-left-story-panel-${info.project.name}.png` });
  await captureMatterOpened(page, why, `why-left-matter-opened-entry-${info.project.name}`);
  await page.keyboard.press("Escape");
  await expect(why).toHaveCount(0);
  await expect(story).toBeVisible();
  // A storyline's stage, where a story runs by now.
  const stage = story.getByTestId("story-stage").filter({ has: page.getByTestId("why-button") }).first();
  if ((await stage.count()) > 0) {
    const w = await openWhy(page, stage, null);
    await expect(w.getByTestId("why-step").first().locator(".why-text")).not.toHaveText(RAW);
    await captureMatterOpened(page, w, `why-left-matter-opened-stage-${info.project.name}`);
    await page.keyboard.press("Escape");
    await expect(w).toHaveCount(0);
  }
});
