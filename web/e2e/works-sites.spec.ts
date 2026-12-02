import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { devices, expect, test, type Browser, type Page, type TestInfo } from "@playwright/test";
import { seedFor } from "./seeds";

// Works you can see (DEC-099; M6 checklist, "The player's impact", "make it
// visible"). A real world from tests/seeds.json (`works_site_at_home_early`:
// a flood wall approved in the player's town within the turns it names, its
// building begun later). The spec ends turns until the engine's town state
// (`window.__townPlan.state`) reports the wall with its site, checks the
// street laid it along the water's edge (`TownMap.works`: the works kit's
// site, no cue), photographs it approved (the site board), opens the town
// map and finds the neighbourhood's law badge named in its text, then ends
// turns until the wall is being built and photographs it again. Nothing here
// decides a works, a stage or a site.
//
// On the phone project the game runs in an iPhone 13's viewport (390 × 664,
// touch, device scale 3); screenshots go to the worktree's shots/ as well.

const here = path.dirname(fileURLToPath(import.meta.url));
const SHOTS = path.resolve(here, "../../shots");
const REQ = "works_site_at_home_early";
const need = (JSON.parse(readFileSync(path.resolve(here, "../../tests/seeds.json"), "utf8")) as Record<string, { needs: string }>)[REQ]?.needs ?? "";
const SITE_TURNS = Number(/within (\d+) turns, a flood wall/.exec(need)?.[1] ?? 0);
const BUILT_TURNS = Number(/begun within (\d+) turns/.exec(need)?.[1] ?? 0);

interface Works {
  id: number;
  hood: number;
  form: string;
  stage: string;
  site: { pieces?: { x: number; y: number }[]; yard: { x: number; y: number }; front: [number, number] };
}
interface Probes {
  __townPlan?: { state?: { hoods: { id: number; marks?: { kind: string; works?: { id: number; ground: string; stage: string } }[] }[] } };
  __townStreet?: {
    minutes: number;
    target: number;
    view: {
      map: { width: number; height: number; terrain: Uint8Array | number[]; works?: Works[]; props: { law?: number; kind: string }[] };
      centreOn(x: number, y: number): void;
      toScreen(x: number, y: number): { x: number; y: number };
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

const endTurn = async (page: Page) => {
  const before = await page.locator(".gamebar-date strong").textContent();
  await page.getByRole("button", { name: "End turn" }).click();
  await expect(page.locator(".gamebar-date strong")).not.toHaveText(before ?? "", { timeout: 30_000 });
  // The night passes by itself. Nothing the turn opened is answered or dismissed: the world stays the idle one
  // the seed cache describes (a decision put off or an ask declined is a command, and the world moves on another way).
  await expect(page.getByTestId("turn-passage")).toHaveCount(0, { timeout: 30_000 });
  // Election night covers the street until it is read: closing it is the screen's own (the engine is not asked).
  const night = page.getByRole("dialog", { name: "Election night" });
  const end = page.getByRole("button", { name: "End turn" });
  await expect(end.or(night).first()).toBeVisible({ timeout: 30_000 });
  if (await night.isVisible().catch(() => false)) {
    await night.getByRole("button", { name: "Continue" }).last().click();
    await expect(night).toHaveCount(0, { timeout: 10_000 });
  }
  await expect(end).toBeEnabled({ timeout: 30_000 });
};

/** The flood wall the state reports (its stage), and the site the street laid for it, once the street has caught up. */
async function wall(page: Page): Promise<{ reported: string | null; drawn: Works | null }> {
  return page.evaluate(() => {
    const w = window as unknown as Probes;
    let reported: { id: number; stage: string } | null = null;
    for (const h of w.__townPlan?.state?.hoods ?? []) for (const m of h.marks ?? []) if (m.works?.ground === "bank" && !reported) reported = { id: m.works.id, stage: m.works.stage };
    const drawn = (w.__townStreet?.view.map.works ?? []).find((x) => x.id === reported?.id && x.stage === reported?.stage) ?? null;
    return { reported: reported?.stage ?? null, drawn };
  });
}

/** End turns until the state reports the wall (at `stage`, if named) and the street draws it so. */
async function until(page: Page, turns: number, stage?: string): Promise<Works> {
  for (let t = 0; t <= turns; t++) {
    if (t > 0) await endTurn(page);
    let got: { reported: string | null; drawn: Works | null } = { reported: null, drawn: null };
    await expect
      .poll(
        async () => {
          got = await wall(page);
          return got.reported === null || got.drawn !== null;
        },
        { timeout: 20_000 },
      )
      .toBe(true);
    if (got.drawn && (stage === undefined || got.drawn.stage === stage)) return got.drawn;
  }
  throw new Error(`no flood wall ${stage ?? ""} in the player's town within ${turns} turns`);
}

async function photograph(page: Page, info: TestInfo, name: string, x: number, y: number) {
  await page.evaluate(
    ([x, y]) => (window as unknown as Probes).__townStreet?.view.centreOn(x + 0.5, y + 0.5),
    [x, y] as const,
  );
  await page.waitForTimeout(600);
  const png = await page.screenshot();
  const file = `${name}-${info.project.name}`;
  writeFileSync(info.outputPath(`${file}.png`), png);
  void info.attach(file, { body: png, contentType: "image/png" });
  mkdirSync(SHOTS, { recursive: true });
  writeFileSync(path.join(SHOTS, `${file}.png`), png);
}

test("a flood wall approved in the player's town stands on its bank by its stage, and the town map names it", async ({ browser, page }, info) => {
  test.setTimeout(900_000);
  expect(SITE_TURNS, `the turn limits in tests/seeds.json's ${REQ}`).toBeGreaterThan(0);
  expect(BUILT_TURNS).toBeGreaterThan(SITE_TURNS);
  const p = await pageFor(browser, page, info);
  await start(p, seedFor(REQ));
  await expect.poll(() => p.evaluate(() => (window as unknown as Probes).__townPlan?.state !== undefined), { timeout: 20_000 }).toBe(true);
  expect((await wall(p)).reported).toBeNull();

  // Approved: the works kit's site on the bank (no cue for it), drawn from the state.
  // The browser's turns can fall a few behind the lab's idle ones (a decision closed rather than left to lapse): a margin.
  const approved = await until(p, 2 * SITE_TURNS);
  expect(approved.form).toBe("flood_wall");
  const onBank = await p.evaluate((w) => {
    const map = (window as unknown as Probes).__townStreet?.view.map;
    if (!map) return null;
    const W = map.width;
    const water = (c: number) => map.terrain[c] === 5;
    return (w.site.pieces ?? []).map((q) => {
      const c = q.y * W + q.x;
      return !water(c) && [c - W, c + W, c - 1, c + 1].some((n) => n >= 0 && n < W * map.height && water(n));
    });
  }, approved);
  expect(onBank?.length).toBeGreaterThanOrEqual(2);
  expect(onBank?.every(Boolean), "every piece of the wall on the water's edge").toBe(true);
  // No works cue for it: the kit draws the site.
  expect(await p.evaluate((hood) => ((window as unknown as Probes).__townStreet?.view.map.props ?? []).filter((x) => x.law === hood && x.kind.startsWith("cue_law_works")).length, approved.hood)).toBe(0);
  const [fx, fy] = approved.site.front;
  await photograph(p, info, `works-${approved.stage}`, fx, fy);

  // The town map: the neighbourhood's badge, and its text names the works.
  await p.getByTestId("town-map-button").click();
  await expect(p.getByTestId("town-map-overlay")).toBeVisible();
  const hood = p.getByTestId(`map-streets-${approved.hood}`);
  await expect(hood).toHaveAttribute("data-laws", /works/);
  await expect(hood).toHaveAttribute("aria-label", /laws you can see here: works approved, not yet begun/);
  await expect(p.getByTestId("town-map-canvas")).toHaveAttribute("aria-label", /neighbourhoods? shows? .*marks?/);
  await p.waitForTimeout(800);
  const map = await p.screenshot();
  writeFileSync(info.outputPath(`works-map-${info.project.name}.png`), map);
  mkdirSync(SHOTS, { recursive: true });
  writeFileSync(path.join(SHOTS, `works-map-${info.project.name}.png`), map);
  await p.keyboard.press("Escape");
  const close = p.getByRole("button", { name: "Close the map" });
  if (await close.isVisible().catch(() => false)) await close.click();
  await expect(p.getByTestId("town-map-overlay")).toHaveCount(0, { timeout: 10_000 });

  // Being built: the same site, at its new stage.
  const building = await until(p, BUILT_TURNS, "building");
  expect(building.site).toEqual(approved.site);
  await photograph(p, info, `works-${building.stage}`, fx, fy);
  if (p !== page) await p.context().close();
});
