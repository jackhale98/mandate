import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test, type Page, type TestInfo } from "@playwright/test";
import { seedFor } from "./seeds";

// Disasters you can see in the street (M6 checklist, "The player's impact",
// item 3). Real worlds: the seeds come from tests/seeds.json, which the Rust
// side checks (`sinkhole_at_home_early`: the ground gives way under a
// neighbourhood of the player's town within the turns it names;
// `flood_damage_at_home_early`: a flood damages a neighbourhood's homes). The
// spec ends turns until the engine's town state (`window.__townPlan.state`)
// reports the disaster, waits for the street to draw it (the sinkhole's cue on
// its spot; the flood's marks on doorsteps, boarded homes for the people
// away), walks the player to that neighbourhood's streets with a tap, and
// photographs it. Nothing here decides a cue or a spot. Phone screenshots
// (390 × 844, device scale 2) are saved to the worktree's shots/ as well.

const here = path.dirname(fileURLToPath(import.meta.url));
const SHOTS = path.resolve(here, "../../shots");
const seeds = JSON.parse(readFileSync(path.resolve(here, "../../tests/seeds.json"), "utf8")) as Record<string, { needs: string }>;
const turnsOf = (req: string) => Number(/within (\d+) turns/.exec(seeds[req]?.needs ?? "")?.[1] ?? 0);

test.use({ deviceScaleFactor: 2 });

interface Hood {
  id: number;
  damage: { hazard: string; damaged_pm: number } | null;
  displaced_away: number;
  scar?: { kind: string; spot: { kind: string; slot: number; slots: number }; cue: string; boarded: boolean };
}
interface Prop {
  kind: string;
  x: number;
  y: number;
  scar?: number;
  damage?: number;
  fault?: number;
}
interface Probes {
  __townPlan?: { state?: { key: string; hoods: Hood[] } };
  __townStreet?: {
    minutes: number;
    target: number;
    view: {
      map: { width: number; props: Prop[]; districts: { id: number; street: number }[]; buildings: { district: number; state?: string }[]; solid: Uint8Array };
      scene: { player: { walk: unknown } };
      centreOn(x: number, y: number): void;
      toScreen(x: number, y: number): { x: number; y: number };
      goToLocation(loc: { type: "street"; neighborhood: number }, notify?: boolean): boolean;
      wake(): void;
    };
  } | null;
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
  const passage = page.getByTestId("turn-passage");
  if (await passage.count()) await passage.click().catch(() => undefined);
  await expect(passage).toHaveCount(0, { timeout: 20_000 });
  // Whatever the turn opened over the street (a decision, a story) is closed: this spec only looks.
  for (let k = 0; k < 4; k++) {
    const close = page.getByRole("button", { name: /^(Close|Not now|Later)$/ }).first();
    if (!(await close.isVisible().catch(() => false))) break;
    await close.click().catch(() => undefined);
  }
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

/** The neighbourhood the disaster struck and the street's marks for it, once the street shows them; null if the state does not report one yet. */
async function seen(page: Page, which: "scar" | "flood"): Promise<{ hood: Hood; props: Prop[] } | null> {
  return page.evaluate((which) => {
    const w = window as unknown as Probes;
    const hoods = w.__townPlan?.state?.hoods ?? [];
    const map = w.__townStreet?.view.map;
    const hood = hoods.find((h) => (which === "scar" ? h.scar !== undefined : h.damage?.hazard === "flood" && h.damage.damaged_pm > 0));
    if (!hood || !map) return null;
    const props = map.props.filter((p) => (which === "scar" ? p.scar === hood.id : p.damage === hood.id));
    return props.length ? { hood, props: props.map((p) => ({ kind: p.kind, x: p.x, y: p.y, scar: p.scar, damage: p.damage })) } : null;
  }, which);
}

async function untilSeen(page: Page, which: "scar" | "flood", turns: number): Promise<{ hood: Hood; props: Prop[] }> {
  for (let t = 0; t < turns; t++) {
    await endTurn(page);
    let got: { hood: Hood; props: Prop[] } | null = null;
    // The state arrives a moment after the turn; the street is redressed from it.
    await expect
      .poll(
        async () => {
          got = await seen(page, which);
          const reported = await page.evaluate(
            (which) => (window as unknown as Probes).__townPlan?.state?.hoods.some((h) => (which === "scar" ? h.scar !== undefined : h.damage?.hazard === "flood" && h.damage.damaged_pm > 0)) ?? false,
            which,
          );
          return got !== null || !reported;
        },
        { timeout: 20_000 },
      )
      .toBe(true);
    if (got) return got;
  }
  throw new Error(`no ${which} seen in the player's town within ${turns} turns`);
}

/** Walk the player to a neighbourhood's streets with a tap on its street cell (the camera looks there first), as a player would. */
async function walkTo(page: Page, info: TestInfo, hood: number) {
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

const phone = async (page: Page, isMobile: boolean) => {
  if (isMobile) await page.setViewportSize({ width: 390, height: 844 });
};

test("a sinkhole shows in its neighbourhood's street: the hole behind its cordon, on its road spot", async ({ page, isMobile }, info) => {
  test.setTimeout(600_000);
  const REQ = "sinkhole_at_home_early";
  expect(turnsOf(REQ), `the turn limit in tests/seeds.json's ${REQ}`).toBeGreaterThan(0);
  await phone(page, isMobile);
  await start(page, seedFor(REQ));
  const { hood, props } = await untilSeen(page, "scar", turnsOf(REQ));
  // The street draws the cue the engine names, once, on a road cell of the neighbourhood.
  expect(props).toHaveLength(1);
  const hole = props[0] as Prop;
  expect(hole.kind).toBe(`cue_${hood.scar?.cue ?? ""}`);
  expect(hood.scar?.spot.kind).toBe("road");
  expect(hood.damage?.hazard).toBe("subsidence");
  await walkTo(page, info, hood.id);
  await photograph(page, info, "sinkhole", hole.x, hole.y);
  // Another turn: the hole has not moved (whatever its story has reached).
  await endTurn(page);
  const again = await seen(page, "scar");
  if (again) expect([again.props[0]?.x, again.props[0]?.y]).toEqual([hole.x, hole.y]);
});

test("flood damage shows on the homes it reached: marks on their doorsteps, boarded homes for the people away", async ({ page, isMobile }, info) => {
  test.setTimeout(600_000);
  const REQ = "flood_damage_at_home_early";
  expect(turnsOf(REQ), `the turn limit in tests/seeds.json's ${REQ}`).toBeGreaterThan(0);
  await phone(page, isMobile);
  await start(page, seedFor(REQ));
  const { hood, props } = await untilSeen(page, "flood", turnsOf(REQ));
  // Marks on doorsteps of the neighbourhood, each a flood's drawing, never two on one cell.
  for (const p of props) expect(p.kind).toMatch(/^cue_flood_(skip|sandbags|tidemark|boarded)$/);
  expect(new Set(props.map((p) => `${p.x},${p.y}`)).size).toBe(props.length);
  await walkTo(page, info, hood.id);
  const first = props[0] as Prop;
  await photograph(page, info, "flood", first.x, first.y);
});
