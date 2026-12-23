import { expect, test, type Page } from "@playwright/test";
import { audit } from "./axe";
import { endTurnSettled, playTo, startRun } from "./midrun";
import { officeFigures, openPeople, openPocket, openRow, pocketMenu, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// The accessibility audit of the key screens (DEC-051; M6 checklist, "the
// accessibility layer"): axe-core (WCAG 2.2 A and AA, best practices) in the
// dark and the light theme, on the phone and the desktop project. No serious
// or critical violation anywhere (./axe.ts). The canvas street, rooms and map
// are not read by axe: their text alternatives are held by
// a11y-keyboard.spec.ts and a11y-reader.spec.ts.

declare global {
  interface Window {
    __interior?: { view: { walkToHotspot: (id: string) => void }; hotspots: string[] } | null;
  }
}

const begin = async (page: Page, seed: string) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
};

const closePocket = async (page: Page) => {
  if ((await page.getByTestId("pocket").count()) === 0) return;
  await page.keyboard.press("Escape");
  // The pocket slides away on a timer, which a loaded machine has been seen to hold up for over 4 s.
  await expect(page.getByTestId("pocket")).toHaveCount(0, { timeout: 30_000 });
};

/** Sheets slide in; axe reads colours, so let them land. */
const settle = (page: Page) =>
  page.evaluate(() => Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined))));

test.beforeEach(async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
});

test("the landing page, the title, Settings and the draft's front pages", async ({ page }, info) => {
  test.setTimeout(300_000);
  await page.goto("../");
  await expect(page.locator("h1").first()).toBeVisible();
  await audit(page, info, "landing");

  await page.goto("./");
  await expect(page.getByTestId("draft-start")).toBeVisible();
  await audit(page, info, "title");
  const fold = page.getByTestId("setup");
  if (!(await fold.evaluate((d) => (d as HTMLDetailsElement).open))) await fold.locator("summary").click();
  await expect(page.getByPlaceholder("e.g. 20260")).toBeVisible();
  await audit(page, info, "title-setup");

  await page.getByTestId("open-settings-title").click();
  const settings = page.getByRole("dialog", { name: "Settings" });
  await expect(settings).toBeVisible();
  await settle(page);
  await audit(page, info, "settings");
  await settings.getByTestId("settings-done").click();
  await expect(settings).toHaveCount(0);

  await page.getByPlaceholder("e.g. 20260").fill("3");
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin a career" }).click();
  await expect(page.getByRole("heading", { name: "The presses are rolling" })).toBeVisible({ timeout: 10_000 });
  await audit(page, info, "presses", { themes: ["dark"] });
  const papers = page.getByRole("list", { name: "Front pages" }).getByTestId("draft-opening");
  await expect(papers).toHaveCount(3, { timeout: 150_000 });
  await expect(papers.first().getByTestId("paper-photo")).toHaveAttribute("data-drawn", "1", { timeout: 60_000 });
  await audit(page, info, "front-pages");
});

test("the street, the pocket, a conversation, the town map, the turn's passage, a room, the epilogue and the career card", async ({ page }, info) => {
  test.setTimeout(300_000);
  await begin(page, "31337");
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
  await audit(page, info, "street");

  // The pocket: Today, then the Notebook's tabs.
  const pocket = await openPocket(page, "today");
  await settle(page);
  await audit(page, info, "pocket-today");
  await openPocket(page, "places");
  await audit(page, info, "notebook-places");
  await openPocket(page, "town");
  await audit(page, info, "notebook-town");
  await openPocket(page, "policies");
  await audit(page, info, "notebook-policies");
  await openPeople(page);
  await audit(page, info, "notebook-people");

  // A conversation from the Notebook's People: Talk when they are here, else (walking first, DEC-088 amended
  // 2026-12-09) "Go to them" goes there and the talk opens at them.
  const first = officeFigures(pocket).first();
  if ((await first.getByTestId("talk-button").count()) > 0) await first.getByTestId("talk-button").first().click();
  else await first.getByRole("button", { name: /^Go to them: / }).click();
  const talk = page.getByRole("dialog", { name: /^Talking with / });
  await expect(talk).toBeVisible();
  await settle(page);
  await audit(page, info, "talk");
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("talk-panel")).toHaveCount(0);
  await closePocket(page);

  // The town map.
  await page.getByTestId("town-map-button").click();
  await expect(page.getByTestId("town-map-overlay")).toBeVisible();
  await expect(page.getByTestId("town-map-canvas")).toBeVisible();
  // The map's buttons sit on its buildings, which touch at the town's zoom: each is at least 24 px, but a
  // neighbour can cover part of one. WCAG 2.5.8's "equivalent" exception: the same places are 44 px buttons in
  // the map's list and the Places tab (DEC-051).
  await audit(page, info, "town-map", { except: [{ rule: "target-size", within: "data-hotspot", why: "WCAG 2.5.8 equivalent: the map's list" }] });
  await page.getByTestId("town-map-close").click();
  await expect(page.getByTestId("town-map-overlay")).toHaveCount(0);

  // The turn's passage (it lasts seconds: the card alone, one theme a turn).
  for (const theme of ["dark", "light"] as const) {
    await page.getByRole("button", { name: "End turn" }).click();
    await expect(page.getByTestId("turn-passage")).toBeVisible();
    // Read once its fade-in is over (small notes 8): axe blends a fading element's colours, and the date
    // (12.5:1 on the card in the dark theme, in every phase) once measured under 4.5:1 mid-fade on CI.
    await page.waitForFunction(() => {
      const el = document.querySelector("[data-testid='turn-passage']");
      return !el || el.getAnimations().every((a) => a.playState !== "running" || (a as CSSAnimation).animationName !== "fade-in");
    });
    await audit(page, info, `passage-${theme}`, { include: "[data-testid='turn-passage']", themes: [theme] });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  }

  // A room: the Places tab walks into the town hall; its list; a counter's sheet.
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  await expect(page.locator("[data-testid='interior'][data-ready='1']")).toBeVisible({ timeout: 60_000 });
  await audit(page, info, "interior");
  await page.evaluate(() => window.__interior?.view.walkToHotspot("window2"));
  const hot = page.getByTestId("interior-hotspot");
  await expect(hot).toBeVisible({ timeout: 20_000 });
  await settle(page);
  await audit(page, info, "interior-hotspot");
  await page.keyboard.press("Escape");
  await expect(hot).toHaveCount(0);
  await page.getByTestId("interior-list").click();
  await expect(page.getByTestId("place-panel")).toBeVisible();
  await settle(page);
  await audit(page, info, "place-panel");
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("place-panel")).toHaveCount(0);

  // Step away: the epilogue and the career card.
  await (await pocketMenu(page)).getByTestId("open-step-away").click();
  await expect(page.getByTestId("step-away-dialog")).toBeVisible();
  await audit(page, info, "step-away");
  await page.getByTestId("step-away-yes").click();
  const epilogue = page.getByTestId("epilogue");
  await expect(epilogue).toBeVisible({ timeout: 30_000 });
  await expect(epilogue.getByTestId("career-card")).toBeVisible({ timeout: 90_000 });
  await settle(page);
  await audit(page, info, "epilogue");
});

test("a decision and an ask", async ({ page }, info) => {
  test.setTimeout(240_000);
  await begin(page, seedFor("decision_waits_early"));
  const decisionWaits = async () => {
    if ((await page.getByTestId("needs-badge").count()) === 0) return false;
    const pocket = await openPocket(page);
    await expect(pocket.locator("[data-need]").first()).toBeVisible();
    return (await pocket.locator("[data-need='decision']").count()) > 0;
  };
  for (let turn = 1; turn <= 10 && !(await decisionWaits()); turn++) {
    await closePocket(page);
    // The night has passed (its card is not part of the screen being audited).
    await endTurnSettled(page);
    await expect(page.getByText(`Turn ${turn}`, { exact: false }).first()).toBeVisible();
  }
  const pocket = await openPocket(page);
  await audit(page, info, "pocket-needs");
  await pocket.getByTestId("pocket-needs").getByRole("button", { name: "Choose" }).first().click();
  const sheet = page.getByTestId("decision-sheet");
  await expect(sheet).toBeVisible();
  await settle(page);
  await audit(page, info, "decision");
  await sheet.getByTestId("decision-options").locator("button:enabled").first().click();
  await expect(sheet.getByTestId("decision-aftermath")).toBeVisible();
  await audit(page, info, "decision-aftermath");

  await begin(page, seedFor("ask_town_hall_and_another_offered"));
  const offers = async () => (await openPocket(page, "today")).locator('li[data-need="ask_offer"]').count();
  for (let i = 0; i < 4 && (await offers()) === 0; i++) {
    await closePocket(page);
    const before = await page.locator(".gamebar-date strong").textContent();
    await endTurnSettled(page);
    await expect(page.locator(".gamebar-date strong")).not.toHaveText(before ?? "", { timeout: 30_000 });
  }
  const today = await openPocket(page, "today");
  const ask = today.locator('li[data-need="ask_offer"]').first();
  await openRow(ask);
  await expect(ask.getByRole("button", { name: /^Accept: / })).toBeVisible();
  await audit(page, info, "ask");
});

test("the proposal sheet", async ({ page }, info) => {
  test.setTimeout(240_000);
  // Quick mode: the Places tab opens the town hall's panel (its desk) rather than walking into the room.
  await quickMode(page);
  await startRun(page, seedFor("proposal_at_the_desk_and_the_mine"));
  await playTo(page, 6);
  const pocket = await showPlaces(page);
  await pocket.getByTestId("spot-town_hall").first().click();
  const hall = page.getByTestId("place-panel");
  await expect(hall).toBeVisible();
  if ((await hall.getByTestId("you-are-here-panel").count()) === 0) await hall.getByRole("button", { name: "Go here" }).click();
  const desk = hall.getByTestId("desk-proposals");
  await expect(desk).toBeVisible();
  await desk.locator('li[data-level]:not([data-level="heard"])').first().locator("button.rw-go").click();
  const sheet = page.getByTestId("proposal-sheet");
  await expect(sheet.getByTestId("proposal-package")).toBeVisible();
  await settle(page);
  await audit(page, info, "proposal");
});

test("a debate (an exchange scene)", async ({ page }, info) => {
  test.setTimeout(300_000);
  // 4242 until the law-impact and elections tuning (2026-12-15): a favor debt
  // leads its campaign chapter and holds its one scene; 4243 debates on turn 22.
  // 4245 from 2026-12-16 (need added to a police law's approval moved the
  // worlds: 4243 holds no debate); it debates on turn 22.
  // 4247 from 2026-12-23 (a law's labour-supply effect counts once), as in
  // exchange.spec.ts; turn 22.
  await startRun(page, "4247", false);
  await playTo(page, 22);
  const pocket = await openPocket(page, "today");
  const row = pocket.locator("[data-need='scene']").first();
  await expect(row).toBeVisible();
  await row.locator(".rw-main").click();
  const scene = page.getByTestId("scene");
  await expect(scene).toHaveAttribute("data-phase", "open", { timeout: 20_000 });
  await settle(page);
  await audit(page, info, "exchange");
  await scene.getByTestId("scene-begin").click();
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
  await settle(page);
  await audit(page, info, "exchange-round");
  if ((await scene.getAttribute("data-mode")) !== "plain") await scene.getByTestId("scene-plain-toggle").click();
  await expect(scene).toHaveAttribute("data-mode", "plain");
  await audit(page, info, "exchange-plain");
});
