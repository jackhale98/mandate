import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { devices, expect, test, type Browser, type Page, type TestInfo } from "@playwright/test";
import { openPocket } from "./pocket";
import { seedFor } from "./seeds";

// Works news in Today and "See it" (DEC-099; M6 checklist, "Works you can
// see, rest"). A real world from tests/seeds.json (`works_site_at_home_early`:
// a flood wall approved in the player's town within the turns it names, its
// building begun later). The spec ends turns until the engine's town state
// (`window.__townPlan.state`) reports the works and the street draws it;
// opens Today, finds the works' row (its news, its stage, See it), taps See
// it and follows the player to the site in the street
// (`TownScene.playerCell` on or beside the cells the street laid the site
// on), and photographs Today and the site. Then it ends turns until the
// building has begun and Today says so. Nothing here decides a works, its
// news, its stage or its site. (An idle world's act ends before a works
// opens: the opening's Today row and See it are the engine's test,
// `crates/mandate-wasm/tests/works_news.rs`, and the row's own,
// `WorksNews.test.tsx`.)
//
// On the phone project the game runs in an iPhone 13's viewport (390 × 664,
// touch, device scale 3); screenshots go to the worktree's shots/ as well.

const here = path.dirname(fileURLToPath(import.meta.url));
const SHOTS = path.resolve(here, "../../shots");
const REQ = "works_site_at_home_early";
const need = (JSON.parse(readFileSync(path.resolve(here, "../../tests/seeds.json"), "utf8")) as Record<string, { needs: string }>)[REQ]?.needs ?? "";
const SITE_TURNS = Number(/within (\d+) turns, a flood wall/.exec(need)?.[1] ?? 0);
const BUILT_TURNS = Number(/begun within (\d+) turns/.exec(need)?.[1] ?? 0);

interface Site {
  pieces?: { x: number; y: number }[];
  slot?: { x: number; y: number; w: number; h: number };
  basin?: { x: number; y: number; w: number; h: number };
  cells?: [number, number][];
  yard: { x: number; y: number; w: number; h: number };
  front: [number, number];
  entrance: [number, number];
}
interface Works {
  id: number;
  hood: number;
  form: string;
  stage: string;
  site: Site;
}
interface Probes {
  __townPlan?: { state?: { hoods: { id: number; marks?: { kind: string; works?: { id: number; stage: string } }[] }[] } };
  __townStreet?: {
    view: {
      map: { width: number; works?: Works[] };
      scene: { playerCell: number };
      centreOn(x: number, y: number): void;
    };
  } | null;
}

async function pageFor(browser: Browser, page: Page, info: TestInfo): Promise<Page> {
  if (info.project.name !== "phone") return page;
  const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
  const ctx = await browser.newContext({ ...iphone, baseURL: info.project.use.baseURL });
  return ctx.newPage();
}

const start = async (page: Page, seed: string) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 60_000 });
};

const closePocket = async (page: Page) => {
  if ((await page.getByTestId("pocket").count()) > 0) await page.getByTestId("pocket").getByRole("button", { name: "Close" }).first().click();
  await expect(page.getByTestId("pocket")).toHaveCount(0, { timeout: 10_000 });
};

const endTurn = async (page: Page) => {
  await closePocket(page);
  const before = await page.locator(".gamebar-date strong").textContent();
  await page.getByRole("button", { name: "End turn" }).click();
  await expect(page.locator(".gamebar-date strong")).not.toHaveText(before ?? "", { timeout: 30_000 });
  // The night passes by itself; nothing the turn opened is answered (the idle world the seed cache describes).
  await expect(page.getByTestId("turn-passage")).toHaveCount(0, { timeout: 30_000 });
  const night = page.getByRole("dialog", { name: "Election night" });
  const end = page.getByRole("button", { name: "End turn" });
  await expect(end.or(night).first()).toBeVisible({ timeout: 30_000 });
  if (await night.isVisible().catch(() => false)) {
    await night.getByRole("button", { name: "Continue" }).last().click();
    await expect(night).toHaveCount(0, { timeout: 10_000 });
  }
  await expect(end).toBeEnabled({ timeout: 30_000 });
};

/** The works the street draws now, once it has caught up with the state's marks. */
async function drawn(page: Page): Promise<Works[]> {
  let out: Works[] = [];
  await expect
    .poll(
      async () => {
        const r = await page.evaluate(() => {
          const w = window as unknown as Probes;
          const reported = (w.__townPlan?.state?.hoods ?? []).flatMap((h) => (h.marks ?? []).flatMap((m) => (m.works ? [m.works] : [])));
          const drawn = w.__townStreet?.view.map.works ?? [];
          const caught = reported.every((r) => drawn.some((d) => d.id === r.id && d.stage === r.stage) || !drawn.some((d) => d.id === r.id));
          return { caught, drawn };
        });
        out = r.drawn;
        return r.caught;
      },
      { timeout: 20_000 },
    )
    .toBe(true);
  return out;
}

/** Every cell a site stands on. */
function siteCells(s: Site, W: number): number[] {
  const out: number[] = [];
  const rect = (r: { x: number; y: number; w: number; h: number }) => {
    for (let y = r.y; y < r.y + r.h; y++) for (let x = r.x; x < r.x + r.w; x++) out.push(y * W + x);
  };
  for (const p of s.pieces ?? []) out.push(p.y * W + p.x);
  for (const [x, y] of s.cells ?? []) out.push(y * W + x);
  if (s.slot) rect(s.slot);
  if (s.basin) rect(s.basin);
  rect(s.yard);
  out.push(s.front[1] * W + s.front[0], s.entrance[1] * W + s.entrance[0]);
  return out;
}

async function photograph(page: Page, info: TestInfo, name: string, at?: [number, number]) {
  if (at)
    await page.evaluate(
      ([x, y]) => (window as unknown as Probes).__townStreet?.view.centreOn(x + 0.5, y + 0.5),
      at,
    );
  await page.waitForTimeout(700);
  const png = await page.screenshot();
  const file = `${name}-${info.project.name}`;
  writeFileSync(info.outputPath(`${file}.png`), png);
  void info.attach(file, { body: png, contentType: "image/png" });
  mkdirSync(SHOTS, { recursive: true });
  writeFileSync(path.join(SHOTS, `${file}.png`), png);
  return png;
}

/** End turns (at most `turns`) until the street draws a works the kit draws, at `stage` if named. */
async function until(page: Page, turns: number, stage?: string): Promise<Works> {
  for (let t = 0; t <= turns; t++) {
    if (t > 0) await endTurn(page);
    const w = (await drawn(page)).find((x) => stage === undefined || x.stage === stage);
    if (w) return w;
  }
  throw new Error(`no works ${stage ?? ""} in the player's town within ${turns} turns`);
}

/** Today's row for a works: its news and stage, as the engine lists them. */
async function todayRow(page: Page, w: Works, news: RegExp) {
  const pocket = await openPocket(page, "today");
  const row = pocket.getByTestId(`works-${w.id}`);
  await expect(row).toBeVisible({ timeout: 10_000 });
  await expect(row).toHaveAttribute("data-news", news);
  await expect(row).toHaveAttribute("data-stage", w.stage);
  await row.scrollIntoViewIfNeeded();
  return { pocket, row };
}

test("Today lists a works of the player's town with See it, which walks the player to its site", async ({ browser, page }, info) => {
  test.setTimeout(1_200_000);
  expect(SITE_TURNS, `the turn limits in tests/seeds.json's ${REQ}`).toBeGreaterThan(0);
  expect(BUILT_TURNS).toBeGreaterThan(SITE_TURNS);
  const p = await pageFor(browser, page, info);
  await start(p, seedFor(REQ));
  await expect.poll(() => p.evaluate(() => (window as unknown as Probes).__townPlan?.state !== undefined), { timeout: 20_000 }).toBe(true);

  // Approved: Today's row says so, with See it (the player is elsewhere in town).
  // The browser's turns can fall a few behind the lab's idle ones: a margin.
  const approved = await until(p, 2 * SITE_TURNS);
  const { pocket } = await todayRow(p, approved, /approved|began/);
  await photograph(p, info, "works-news-today");
  const see = pocket.getByTestId(`works-see-${approved.id}`);
  await expect(see).toBeVisible();
  await expect(see).toHaveAccessibleName(/^See it: the .+ in .+/);
  await see.click();

  // The street: the pocket gives way and the player walks to the site.
  await expect(p.getByTestId("pocket")).toHaveCount(0, { timeout: 10_000 });
  const W = await p.evaluate(() => (window as unknown as Probes).__townStreet?.view.map.width ?? 0);
  const near = siteCells(approved.site, W);
  await expect
    .poll(
      async () => {
        const c = await p.evaluate(() => (window as unknown as Probes).__townStreet?.view.scene.playerCell ?? -1);
        return near.some((n) => Math.abs((n % W) - (c % W)) + Math.abs(Math.floor(n / W) - Math.floor(c / W)) <= 2);
      },
      { timeout: 60_000, message: "the player walks to the works' site" },
    )
    .toBe(true);
  await photograph(p, info, `works-news-${approved.form}-${approved.stage}`);

  // Building begun: Today says so (no See it while the player stands there), the same site.
  const building = await until(p, BUILT_TURNS, "building");
  expect(building.site).toEqual(approved.site);
  const r = await todayRow(p, building, /began/);
  await expect(r.row).toBeVisible();
  await photograph(p, info, "works-news-today-began");
  await closePocket(p);
  await photograph(p, info, `works-news-${building.form}-building`, building.site.front);
  if (p !== page) await p.context().close();
});
