import { expect, test, type Page, type TestInfo } from "@playwright/test";
import { showPlaces } from "./pocket";
import { streetDrawn } from "./street";

// The night between turns plays once (owner, 2026-12-09, on an iPhone: "when
// a day ends while you are in a building, and then you leave it, it plays the
// full time-change animation a second time"). The street behind a room is
// paused, and its clock moves only on the frames it draws, so the night's ease
// waited behind the room and played in full on the way out. Now the passage
// is shown once, wherever the player is when it falls: in the room, then
// nothing more on the street, nor after the map is opened and closed, nor
// after a reload mid-turn. Runs on desktop and phone.

interface Building {
  index: number;
  x: number;
  y: number;
  w: number;
  h: number;
  home: boolean;
}
interface Probes {
  __townStreet?: {
    view: { map: { buildings: Building[] }; centreOn(x: number, y: number): void; toScreen(x: number, y: number): { x: number; y: number } };
    minutes: number;
    target: number;
  } | null;
  __passages?: number;
}

const watchErrors = (page: Page) => {
  const errors: string[] = [];
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  page.on("pageerror", (e) => errors.push(String(e)));
  return errors;
};

const street = (page: Page) =>
  page.evaluate(() => {
    const s = (window as unknown as Probes).__townStreet;
    return s ? { m: s.minutes, t: s.target } : null;
  });

/** The street's light holds still at the turn's time for a while (no night played over it). */
const holdsStill = async (page: Page, what: string) => {
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
  const first = await street(page);
  expect(first, what).not.toBeNull();
  for (let i = 0; i < 16; i++) {
    const s = await street(page);
    expect(Math.abs((s?.m ?? -1) - (first?.t ?? -2)), `${what}: the street's clock at ${s?.m} (turn's time ${first?.t})`).toBeLessThan(0.5);
    await page.waitForTimeout(100);
  }
};

/** Count every passage card put on the page from now on (a node with its test id added). */
const countPassages = (page: Page) =>
  page.evaluate(() => {
    const w = window as unknown as Probes;
    w.__passages = 0;
    new MutationObserver((list) => {
      for (const r of list)
        for (const n of r.addedNodes)
          if (n instanceof HTMLElement && (n.matches("[data-testid='turn-passage']") || n.querySelector("[data-testid='turn-passage']"))) w.__passages = (w.__passages ?? 0) + 1;
    }).observe(document.body, { childList: true, subtree: true });
  });
const passages = (page: Page) => page.evaluate(() => (window as unknown as Probes).__passages ?? -1);

/** Tap the player's house (a finger on phones, the mouse on desktop): its panel opens. */
const tapHome = async (page: Page, info: TestInfo) => {
  const at = await page.evaluate(() => {
    const v = (window as unknown as Probes).__townStreet?.view;
    const b = v?.map.buildings.find((x) => x.home);
    if (!v || !b) return null;
    v.centreOn(b.x + b.w / 2, b.y + b.h / 2);
    return v.toScreen(b.x + b.w / 2, b.y + b.h / 2);
  });
  const box = await page.locator(".town-street-stage").boundingBox();
  if (!box || !at) throw new Error("no street or no home");
  await streetDrawn(page);
  if (info.project.name === "phone") await page.touchscreen.tap(box.x + at.x, box.y + at.y);
  else await page.mouse.click(box.x + at.x, box.y + at.y);
};

test("a turn ended inside a building passes the night once: not again on the street, after the map, or after a reload", async ({ page }, info) => {
  test.setTimeout(150_000);
  const errors = watchErrors(page);
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill("31337");
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  const endTurn = page.getByRole("button", { name: "End turn" });
  await expect(endTurn).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });

  // Spend a slot (rest at home), so the street stands later in the day than the next morning.
  await tapHome(page, info);
  const panel = page.getByTestId("place-panel");
  await panel.getByTestId("place-action-rest").getByRole("button").last().click();
  await expect(page.getByTestId("hud-slots")).toHaveAttribute("aria-label", "2 slots left this turn");
  await page.keyboard.press("Escape");
  await expect(panel).toHaveCount(0);
  await expect.poll(async () => {
    const s = await street(page);
    return s ? Math.abs(s.m - s.t) : 999;
  }).toBeLessThan(0.5);
  const afternoon = (await street(page))?.t ?? -1;

  // Into the town hall (the Places tab walks in), and end the turn there.
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  await expect(page.locator("[data-testid='interior'][data-ready='1']")).toBeVisible({ timeout: 30_000 });
  await countPassages(page);
  await endTurn.click();
  const passage = page.getByTestId("turn-passage");
  await expect(passage).toBeVisible();
  await expect(passage).toHaveCount(0, { timeout: 30_000 });
  await expect(page.getByText("Turn 1").first()).toBeVisible();

  // Out to the street: the new morning at once, held still; no second night.
  await page.getByTestId("interior-leave").click();
  await expect(page.getByTestId("interior")).toHaveCount(0, { timeout: 15_000 });
  const morning = (await street(page))?.t ?? -1;
  expect(morning).not.toBeCloseTo(afternoon, 0);
  await holdsStill(page, "out of the building");

  // The map opened and closed: nothing plays again.
  await page.getByTestId("town-map-button").click();
  await expect(page.getByTestId("town-map-canvas")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("town-map-overlay")).toHaveCount(0);
  await holdsStill(page, "after the map");

  // Back in and out of a building: nothing plays again either.
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  await expect(page.locator("[data-testid='interior'][data-ready='1']")).toBeVisible({ timeout: 30_000 });
  await page.getByTestId("interior-leave").click();
  await expect(page.getByTestId("interior")).toHaveCount(0, { timeout: 15_000 });
  await holdsStill(page, "in and out again");
  expect(await passages(page)).toBe(1);

  // A reload mid-turn: the street starts at the turn's time, and no passage shows.
  await page.reload();
  await page.getByRole("button", { name: "Continue" }).first().click();
  await countPassages(page);
  await holdsStill(page, "after a reload");
  expect(await street(page).then((s) => s?.t)).toBeCloseTo(morning, 1);
  await expect(passage).toHaveCount(0);
  expect(await passages(page)).toBe(0);
  expect(errors).toEqual([]);
});
