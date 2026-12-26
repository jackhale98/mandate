import { mkdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { type Browser, type Page, type TestInfo } from "@playwright/test";
import { expect, test } from "./csp";
import { quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// Towns gain industry as well as lose it (DEC-110 I3, `docs/design/INDUSTRIES.md`
// "What I3 built"): investment gathers where a town has land for another works,
// and the world opens a works on a new plot. The world is the cached seed's
// (`works_opened_at_home_early` in tests/seeds.json: idle, a works opens on a
// new plot in the player's town within the turns it names, its place listed and
// its opening printed by the town's paper). The spec ends turns until the
// street's plan holds a works place it did not hold before, photographs it, and
// finds the paper's headline and its "Why?". Nothing here decides an opening:
// the plan's places are the engine's town view.
//
// The page is a phone's: 390 × 844 at device scale 2, touch, on either
// project. `PLANT_SHOTS=<dir>` saves the street, the works close up and the
// news line as `plant-opening-*-390.png`.

const here = path.dirname(fileURLToPath(import.meta.url));
const SHOTS = process.env.PLANT_SHOTS;
const REQ = "works_opened_at_home_early";
const seeds = JSON.parse(readFileSync(path.resolve(here, "../../tests/seeds.json"), "utf8")) as Record<string, { needs: string }>;
const TURNS = Number(/within (\d+) turns/.exec(seeds[REQ]?.needs ?? "")?.[1] ?? 0) + 4;
/** Text a player must never be shown: a missing key or an unfilled argument. */
const RAW = /⟦|\{\s*\$/;
const WORKS = ["factory", "mill", "mine", "quarry", "oil_field"];

interface Probes {
  __townStreet?: {
    minutes: number;
    target: number;
    view: {
      map: { places: { place: number; building: number }[]; buildings: { x: number; y: number; w: number; h: number; kind: string; place: number | null }[] };
      centreOn(x: number, y: number): void;
    };
  } | null;
}

async function phone(browser: Browser, info: TestInfo): Promise<Page> {
  const ctx = await browser.newContext({
    viewport: { width: 390, height: 844 },
    deviceScaleFactor: 2,
    isMobile: true,
    hasTouch: true,
    baseURL: info.project.use.baseURL,
  });
  return ctx.newPage();
}

/** The works places the street's plan holds now: place id and its building's centre. */
const worksPlaces = (page: Page) =>
  page.evaluate((kinds) => {
    const map = (window as unknown as Probes).__townStreet?.view.map;
    if (!map) return [];
    const out: { place: number; kind: string; x: number; y: number }[] = [];
    for (const p of map.places) {
      const b = map.buildings[p.building];
      if (b && kinds.includes(b.kind)) out.push({ place: p.place, kind: b.kind, x: b.x + b.w / 2, y: b.y + b.h / 2 });
    }
    return out;
  }, WORKS);

test("a works opens on a new plot in the player's town: the street draws it and the paper prints it", async ({ browser }, info) => {
  test.setTimeout(900_000);
  expect(TURNS, `the turn limit in tests/seeds.json's ${REQ}`).toBeGreaterThan(4);
  const page = await phone(browser, info);
  await quickMode(page);
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  const shot = (name: string) => (SHOTS ? page.screenshot({ path: `${SHOTS}/plant-opening-${name}-390.png` }) : Promise.resolve(Buffer.alloc(0)));

  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seedFor(REQ));
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 60_000 });
  const before = new Set((await worksPlaces(page)).map((w) => w.place));

  const passage = page.getByTestId("turn-passage");
  const endTurn = async () => {
    const date = await page.locator(".gamebar-date strong").textContent();
    await page.getByRole("button", { name: "End turn" }).click();
    await passage.dispatchEvent("click", undefined, { timeout: 2_000 }).catch(() => undefined);
    await expect(passage).toHaveCount(0, { timeout: 60_000 });
    const night = page.getByTestId("election-night");
    if ((await night.count()) > 0) {
      await night.getByRole("button", { name: "Continue" }).last().click();
      await expect(night).toHaveCount(0);
    }
    await expect(page.locator(".gamebar-date strong")).not.toHaveText(date ?? "", { timeout: 30_000 });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  };

  // End turns until the plan holds a works place it did not hold as play began.
  let fresh: { place: number; kind: string; x: number; y: number } | undefined;
  for (let t = 0; t < TURNS && !fresh; t++) {
    await endTurn();
    // A place added in the run is a new plan: wait for the street to draw it.
    await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 60_000 });
    await expect.poll(async () => (await worksPlaces(page)).length, { timeout: 20_000 }).toBeGreaterThan(0);
    fresh = (await worksPlaces(page)).find((w) => !before.has(w.place));
  }
  if (!fresh) throw new Error(`no works opened on a new plot within ${TURNS} turns`);
  const works = fresh;

  // The street: the new works, centred.
  await page.evaluate(([x, y]) => (window as unknown as Probes).__townStreet?.view.centreOn(x, y), [works.x, works.y] as const);
  await page.waitForTimeout(600);
  await shot("street");

  // It is listed among the town's places.
  const pocket = await showPlaces(page);
  await expect(pocket.getByTestId(`spot-${works.kind}`).first()).toBeVisible();
  await page.keyboard.press("Escape");

  // The town's paper prints the opening (the town's news office, else the hall's notice board).
  const paper = page.getByTestId("newspaper");
  const HEADLINE = /New [a-z ]+ for .+: \d+ jobs/;
  let found = false;
  for (let t = 0; t < 4 && !found; t++) {
    await showPlaces(page);
    const office = (await page.getByTestId("spot-news_office").count()) > 0 ? "spot-news_office" : "spot-town_hall";
    const spot = page.getByTestId(office).first();
    await spot.evaluate((el) => el.scrollIntoView({ block: "center" }));
    await spot.click();
    await expect(paper).toBeVisible({ timeout: 30_000 });
    found = (await paper.getByTestId("article").filter({ hasText: HEADLINE }).count()) > 0;
    if (!found) {
      await page.getByTestId("place-panel").getByRole("button", { name: "Close" }).first().click();
      await expect(page.getByTestId("place-panel")).toHaveCount(0);
      await endTurn();
    }
  }
  expect(found, "the town's paper printed the opening").toBe(true);
  const article = paper.getByTestId("article").filter({ hasText: HEADLINE }).first();
  expect((await paper.innerText()).trim()).not.toMatch(RAW);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await article.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await page.waitForTimeout(300);
  await shot("news");

  // Its "Why?" names what opened it.
  await article.getByTestId("why-button").click();
  const why = page.getByTestId("why-panel");
  await expect(why).toBeVisible();
  await expect(why.getByTestId("why-step").first()).toBeVisible();
  expect((await why.innerText()).trim()).not.toMatch(RAW);
  await page.waitForTimeout(300);
  await shot("why");
  await page.context().close();
});
