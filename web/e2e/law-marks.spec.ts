import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { devices, expect, test, type Browser, type Page, type TestInfo } from "@playwright/test";
import { seedFor } from "./seeds";

// Laws you can see in the street (M6 checklist, "The player's impact", item
// 3, "make it visible"). Real worlds: the seeds come from tests/seeds.json,
// which the Rust side checks (`law_mark_at_home_early`: a law passed since
// play began leaves a mark on a neighbourhood of the player's town within
// the turns it names; `homes_law_mark_at_home_early`,
// `grants_law_mark_at_home_early`: a mark of that kind). The
// spec ends turns until the engine's town state (`window.__townPlan.state`)
// reports a law's mark (only a law passed since play began and its state
// leave one: `crates/mandate-wasm/tests/law_marks.rs`),
// waits for the street to draw the mark where the engine says (its cue, in
// its neighbourhood), walks the player there with a tap, and photographs it.
// Nothing here decides a mark, a cue or a spot.
//
// On the phone project the game runs in an iPhone 13's viewport (390 × 664,
// touch, device scale 3, as Playwright's descriptor sets it); screenshots go
// to the worktree's shots/ as well.

const here = path.dirname(fileURLToPath(import.meta.url));
const SHOTS = path.resolve(here, "../../shots");
const seeds = JSON.parse(readFileSync(path.resolve(here, "../../tests/seeds.json"), "utf8")) as Record<string, { needs: string }>;
const turnsOf = (req: string) => Number(/within (\d+) turns/.exec(seeds[req]?.needs ?? "")?.[1] ?? 0);

interface Mark {
  kind: string;
  law: number;
  policy: string;
  cue: string;
  spot?: { kind: string; slot: number; slots: number };
  place?: number;
  count: number;
  works?: { id: number; stage: string };
}
interface Hood {
  id: number;
  marks?: Mark[];
}
interface Prop {
  kind: string;
  x: number;
  y: number;
  law?: number;
}
interface Probes {
  __townPlan?: { state?: { key: string; hoods: Hood[] } };
  __townStreet?: {
    minutes: number;
    target: number;
    view: {
      map: { width: number; props: Prop[]; works?: { id: number; stage: string; form: string; site: { front: [number, number] } }[]; district: Uint8Array | number[]; districts: { id: number; index: number; street: number }[] };
      scene: { player: { walk: unknown } };
      centreOn(x: number, y: number): void;
      toScreen(x: number, y: number): { x: number; y: number };
      goToLocation(loc: { type: "street"; neighborhood: number }, notify?: boolean): boolean;
    };
  } | null;
}

/** The page to play on: the project's own, or on the phone project a fresh iPhone 13 (Chromium with its viewport, touch and scale). */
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
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  // The night passes by itself. Nothing the turn opened is answered or dismissed: the world stays the idle one the
  // seed cache describes (a decision put off or an ask declined is a command, and the world then moves on another way).
  await expect(page.getByTestId("turn-passage")).toHaveCount(0, { timeout: 30_000 });
  await expect
    .poll(
      () =>
        page.evaluate(() => {
          const s = (window as unknown as Probes).__townStreet;
          return s ? Math.abs(s.minutes - s.target) : 999;
        }),
      { timeout: 20_000 },
    )
    .toBeLessThan(2);
};

interface Seen {
  hood: number;
  mark: Mark;
  props: Prop[];
}

/** Each law mark the state reports and the street draws (its props in that neighbourhood with its cue), by kind; empty if none yet. */
async function seen(page: Page): Promise<Seen[]> {
  return page.evaluate(() => {
    const w = window as unknown as Probes;
    const hoods = w.__townPlan?.state?.hoods ?? [];
    const map = w.__townStreet?.view.map;
    if (!map) return [];
    const out: { hood: number; mark: Mark; props: Prop[] }[] = [];
    for (const h of hoods)
      for (const m of h.marks ?? []) {
        // A works the kit draws in full (works-sites.spec.ts): its site, at its front.
        const site = m.works ? map.works?.find((x) => x.id === m.works?.id && x.stage === m.works?.stage) : undefined;
        if (site) {
          out.push({ hood: h.id, mark: m, props: [{ kind: `works_${site.form}`, x: site.site.front[0], y: site.site.front[1], law: h.id }] });
          continue;
        }
        const props = map.props.filter((p) => p.law === h.id && p.kind === `cue_${m.cue}`).map((p) => ({ kind: p.kind, x: p.x, y: p.y, law: p.law }));
        if (props.length) out.push({ hood: h.id, mark: m, props });
      }
    return out;
  });
}

const reported = (page: Page) => page.evaluate(() => (window as unknown as Probes).__townPlan?.state?.hoods.some((h) => (h.marks?.length ?? 0) > 0) ?? false);

/** End turns until the street draws law marks of at least `kinds` kinds (and one of `kind`, if named). */
async function untilSeen(page: Page, turns: number, kinds: number, kind?: string): Promise<Seen[]> {
  for (let t = 0; t < turns; t++) {
    await endTurn(page);
    let got: Seen[] = [];
    // The state arrives a moment after the turn; the street is redressed from it.
    await expect
      .poll(
        async () => {
          got = await seen(page);
          return got.length > 0 || !(await reported(page));
        },
        { timeout: 20_000 },
      )
      .toBe(true);
    if (new Set(got.map((s) => s.mark.kind)).size >= kinds && (kind === undefined || got.some((s) => s.mark.kind === kind))) return got;
  }
  throw new Error(`no law marks (${kind ?? `${kinds} kinds`}) in the player's town within ${turns} turns`);
}

/** Walk the player to a neighbourhood's streets with a tap on its street cell (the camera looks there first), as a player would. */
async function walkTo(page: Page, info: TestInfo, hood: number) {
  await outside(page);
  const at = await page.evaluate((hood) => {
    const v = (window as unknown as Probes).__townStreet?.view;
    const d = v?.map.districts.find((x) => x.id === hood);
    if (!v || !d) return null;
    const x = (d.street % v.map.width) + 0.5;
    const y = Math.floor(d.street / v.map.width) + 0.5;
    v.centreOn(x, y);
    return v.toScreen(x, y);
  }, hood);
  expect(at).not.toBeNull();
  await page.waitForTimeout(300);
  const box = await page.locator(".town-street-stage").boundingBox();
  if (!box || !at) throw new Error("no street");
  if (info.project.name === "phone") await page.touchscreen.tap(box.x + at.x, box.y + at.y);
  else await page.mouse.click(box.x + at.x, box.y + at.y);
  // A tap on the ground walks there; if the tap landed on someone, walk as "See it" does.
  const walking = await page.evaluate(() => (window as unknown as Probes).__townStreet?.view.scene.player.walk != null);
  if (!walking) await page.evaluate((hood) => (window as unknown as Probes).__townStreet?.view.goToLocation({ type: "street", neighborhood: hood }, false), hood);
  await expect.poll(() => page.evaluate(() => (window as unknown as Probes).__townStreet?.view.scene.player.walk == null), { timeout: 60_000 }).toBe(true);
  await outside(page);
}

/** If the player stands inside a building (a tap on its door walks in: the town hall by a central street), step out to the street. */
async function outside(page: Page) {
  const leave = page.getByRole("button", { name: "Leave", exact: true });
  await page.waitForTimeout(300);
  if (await leave.isVisible().catch(() => false)) {
    await leave.click();
    await expect(leave).toBeHidden({ timeout: 20_000 });
    await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 20_000 });
  }
}

/** Look at a cell and photograph the street, and the spot close up. */
async function photograph(page: Page, info: TestInfo, name: string, x: number, y: number) {
  const at = await page.evaluate(
    ([x, y]) => {
      const v = (window as unknown as Probes).__townStreet?.view;
      v?.centreOn(x + 0.5, y + 0.5);
      return v?.toScreen(x + 0.5, y + 0.5) ?? null;
    },
    [x, y] as const,
  );
  expect(at).not.toBeNull();
  await page.waitForTimeout(500);
  const box = await page.locator(".town-street-stage").boundingBox();
  const png = await page.screenshot();
  const close = box && at ? await page.screenshot({ clip: { x: Math.max(0, box.x + at.x - 110), y: Math.max(0, box.y + at.y - 110), width: 220, height: 180 } }) : png;
  const file = `${name}-${info.project.name}`;
  writeFileSync(info.outputPath(`${file}.png`), png);
  void info.attach(file, { body: close, contentType: "image/png" });
  mkdirSync(SHOTS, { recursive: true });
  writeFileSync(path.join(SHOTS, `${file}.png`), png);
  writeFileSync(path.join(SHOTS, `${file}-close.png`), close);
}

/** The mark is drawn as the engine says: its cue, in its neighbourhood, never two on one cell. */
async function drawnAsReported(page: Page, s: Seen) {
  const cells = await page.evaluate((s) => {
    const map = (window as unknown as Probes).__townStreet?.view.map;
    if (!map) return null;
    const d = map.districts.find((x) => x.id === s.hood);
    return s.props.map((p) => ({ cell: p.y * map.width + p.x, inHood: d !== undefined && map.district[p.y * map.width + p.x] === d.index }));
  }, s);
  expect(cells).not.toBeNull();
  if (s.mark.works) return;
  for (const p of s.props) expect(p.kind).toBe(`cue_${s.mark.cue}`);
  expect(new Set(cells?.map((c) => c.cell)).size).toBe(s.props.length);
  // Marks on a spot stand in their neighbourhood; doorsteps and a place's door are the plan's (a front may lie on the street outside).
  if (s.mark.spot) for (const c of cells ?? []) expect(c.inHood).toBe(true);
  if (s.mark.count > 0 && s.mark.kind !== "homes") expect(s.props.length).toBeLessThanOrEqual(s.mark.count);
}

test("a law passed in the player's town leaves its mark in the street, where the engine says", async ({ browser, page }, info) => {
  test.setTimeout(600_000);
  const REQ = "law_mark_at_home_early";
  expect(turnsOf(REQ), `the turn limit in tests/seeds.json's ${REQ}`).toBeGreaterThan(0);
  const p = await pageFor(browser, page, info);
  await start(p, seedFor(REQ));
  // As play begins the street is the town's baseline: no law's mark.
  await expect.poll(() => p.evaluate(() => (window as unknown as Probes).__townPlan?.state !== undefined), { timeout: 20_000 }).toBe(true);
  expect(await reported(p)).toBe(false);
  const all = await untilSeen(p, turnsOf(REQ), 1);
  const first = all[0] as Seen;
  await drawnAsReported(p, first);
  await walkTo(p, info, first.hood);
  const shot = first.props[0] as Prop;
  await photograph(p, info, `law-${first.mark.kind}`, shot.x, shot.y);
  // Another turn: while the law's state lasts its mark keeps its cell.
  await endTurn(p);
  const again = (await seen(p)).find((s) => s.hood === first.hood && s.mark.law === first.mark.law && s.mark.cue === first.mark.cue);
  if (again) expect(again.props.map((x) => [x.x, x.y])).toContainEqual([shot.x, shot.y]);
  if (p !== page) await p.context().close();
});

for (const [kind, REQ, what] of [
  ["homes", "homes_law_mark_at_home_early", "a homes programme's building sites and board"],
  ["grants", "grants_law_mark_at_home_early", "business grants' shop fronts"],
] as const) {
  test(`${what} show in the street of the district the engine names`, async ({ browser, page }, info) => {
    test.setTimeout(600_000);
    expect(turnsOf(REQ), `the turn limit in tests/seeds.json's ${REQ}`).toBeGreaterThan(0);
    const p = await pageFor(browser, page, info);
    await start(p, seedFor(REQ));
    const all = await untilSeen(p, turnsOf(REQ), 1, kind);
    const s = all.find((x) => x.mark.kind === kind) as Seen;
    await drawnAsReported(p, s);
    if (kind === "homes") {
      // The programme's building sites stand in its district (land kept for building, turned to sites).
      const sites = await p.evaluate((hood) => {
        const map = (window as unknown as { __townStreet?: { view: { map: { districts: { id: number; index: number }[]; buildings: { district: number; state?: string }[] } } } }).__townStreet?.view.map;
        const d = map?.districts.find((x) => x.id === hood);
        if (!map || !d) return { sites: 0, plain: 0 };
        const mine = map.buildings.filter((b) => b.district === d.index);
        return { sites: mine.filter((b) => b.state === "construction").length, plain: mine.length };
      }, s.hood);
      // A district with no buildings of its own (its ground all places) has no land to build on: the board alone, on its kerb.
      if (sites.plain > 0) expect(sites.sites).toBeGreaterThan(0);
    }
    await walkTo(p, info, s.hood);
    const shot = s.props[0] as Prop;
    await photograph(p, info, `law-${kind}`, shot.x, shot.y);
    if (p !== page) await p.context().close();
  });
}
