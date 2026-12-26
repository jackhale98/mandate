import { mkdirSync } from "node:fs";
import { expect, test } from "./csp";
import type { Locator, Page, TestInfo } from "@playwright/test";
import { showPlaces } from "./pocket";
import { seedFor } from "./seeds";
import { streetDrawn } from "./street";

// Round 10's interiors (DEC-088; M6 checklist, "More indoor places"): the works (one room for the factory,
// the mill, the mine and the port), the clinic, the school and the business association. Each is walked
// into (a tap on the building, the town map, the Places tab) and entered on arrival, fills the phone's width,
// and has a verb at a hotspot: the tour on the shop floor, the service at the clinic's reception, half an
// hour with the head at the head's office, fundraising with the chair at the chair's desk. Every hotspot is
// reached by a tap on its tile. INTERIOR_SCREENS=<dir> saves the phone screenshots (390×844 at 2×).
const SCREENS = process.env.INTERIOR_SCREENS ?? "";
// The seed's town has all four (tests/seeds.json, `town_with_the_round_ten_rooms`).
const SEED = seedFor("town_with_the_round_ten_rooms");
const WORKS = ["factory", "mill", "mine", "quarry", "oil_field", "port"];

interface RoomPerson {
  key: string;
  spot: string | null;
  role: string;
  extra: boolean;
  label: string | null;
}
interface Probes {
  __townStreet?: {
    view: {
      map: { buildings: { x: number; y: number; w: number; h: number; place: number | null; kind: string }[] };
      centreOn(x: number, y: number): void;
      toScreen(x: number, y: number): { x: number; y: number };
    };
  } | null;
  __interior?: {
    view: {
      room: { w: number; h: number; floor: { x: number; y: number } };
      toScreen(px: number, py: number): { x: number; y: number };
      tileToScreen(t: { x: number; y: number }): { x: number; y: number };
    };
    recipe: string;
    people: RoomPerson[];
    hotspots: string[];
  } | null;
}
const probe = <T>(page: Page, f: (w: Probes) => T) => page.evaluate(`(${f.toString()})(window)`) as Promise<T>;

const watchErrors = (page: Page) => {
  const errors: string[] = [];
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  page.on("pageerror", (e) => errors.push(String(e)));
  return errors;
};

async function start(page: Page) {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(SEED);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
}

/** Look at a place's building (the first of these kinds) and tap it: the player walks to its door and goes in. */
async function tapPlace(page: Page, info: TestInfo, kinds: readonly string[]) {
  const target = await page.evaluate((ks) => {
    const v = (window as unknown as Probes).__townStreet?.view;
    const b = v?.map.buildings.find((x) => ks.includes(x.kind) && x.place !== null);
    if (!v || !b) return null;
    v.centreOn(b.x + b.w / 2, b.y + b.h / 2);
    return v.toScreen(b.x + b.w / 2, b.y + b.h / 2);
  }, kinds);
  expect(target, kinds.join("/")).not.toBeNull();
  const box = await page.locator(".town-street-stage").boundingBox();
  if (!box || !target) throw new Error("no street");
  await streetDrawn(page);
  if (info.project.name === "phone") await page.touchscreen.tap(box.x + target.x, box.y + target.y);
  else await page.mouse.click(box.x + target.x, box.y + target.y);
}

/** Tap a tile of the room (its centre). */
async function tapTile(page: Page, info: TestInfo, t: { x: number; y: number }) {
  const at = await page.evaluate((tile) => (window as unknown as Probes).__interior?.view.tileToScreen(tile), t);
  const stage = await page.locator(".interior-stage").boundingBox();
  if (!at || !stage) throw new Error("no room");
  if (info.project.name === "phone") await page.touchscreen.tap(stage.x + at.x, stage.y + at.y);
  else await page.mouse.click(stage.x + at.x, stage.y + at.y);
}

const inside = (page: Page, recipe: string) => expect(page.locator(`[data-testid='interior'][data-recipe='interior.${recipe}'][data-ready='1']`)).toBeVisible({ timeout: 60_000 });

/** Open a hotspot's sheet by a tap on its tile (the player walks to its stand). */
async function openHotspot(page: Page, info: TestInfo, id: string, tile: { x: number; y: number }) {
  await expect.poll(() => probe(page, (w) => w.__interior?.hotspots ?? [])).toContain(id);
  await expect(page.locator(`.interior-stage .interior-spot-tag[data-hotspot='${id}']`)).toBeVisible();
  const sheet = page.getByTestId("interior-hotspot");
  await tapTile(page, info, tile);
  await expect(sheet).toHaveAttribute("data-hotspot", id, { timeout: 15_000 });
  return sheet;
}

/** The room fills the view: on a phone edge to edge (the frame beside the walls may be cropped), on a desktop at most four CSS px per art pixel. */
async function expectRoomFills(page: Page, info: TestInfo) {
  const stage = await page.locator(".interior-stage").boundingBox();
  const r = await page.evaluate(() => {
    const v = (window as unknown as Probes).__interior?.view;
    if (!v) return null;
    const a = v.toScreen(0, 0);
    const b = v.toScreen(v.room.w, v.room.h);
    return { a, b, wallsL: v.toScreen(v.room.floor.x, 0).x, wallsR: v.toScreen(v.room.w - v.room.floor.x, 0).x, perArt: (b.x - a.x) / v.room.w };
  });
  if (!stage || !r) throw new Error("no room");
  expect(r.wallsL).toBeGreaterThanOrEqual(-0.5);
  expect(r.wallsR).toBeLessThanOrEqual(stage.width + 0.5);
  expect(r.a.y).toBeGreaterThanOrEqual(-0.5);
  expect(r.b.y).toBeLessThanOrEqual(stage.height + 0.5);
  if (info.project.name === "phone") expect(r.b.x - r.a.x, "the room's width on the phone").toBeGreaterThanOrEqual(stage.width * 0.95);
  else expect(r.perArt).toBeLessThanOrEqual(4);
}

/** Whoever the engine says presides here sits or stands at the head's spot. */
async function headAt(page: Page, spot: string) {
  const ps = await probe(page, (w) => w.__interior?.people ?? []);
  const head = ps.find((p) => p.spot === spot);
  if (head) expect(head.role).toBe("head");
}

/** A visit verb done from a hotspot's sheet: the engine's outcome, and the player still inside. */
async function doVerb(page: Page, sheet: Locator, verb: string, outcome: RegExp) {
  const row = sheet.getByTestId(`verb-${verb}`);
  await expect(row).toBeVisible();
  await row.getByRole("button").click();
  await expect(page.getByTestId("toast")).toHaveText(outcome, { timeout: 20_000 });
  await expect(page.getByTestId("interior")).toBeVisible();
}

async function closeSheet(sheet: Locator) {
  if ((await sheet.count()) > 0) await sheet.getByRole("button", { name: "Close" }).click();
  await expect(sheet).toHaveCount(0);
}

async function leave(page: Page) {
  await page.getByTestId("interior-leave").click();
  await expect(page.getByTestId("interior")).toHaveCount(0, { timeout: 15_000 });
}

test("the works by a tap on its building and the clinic by the town map: entered on arrival; the tour on the shop floor, the service at reception", async ({ page }, info) => {
  test.setTimeout(240_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
  const errors = watchErrors(page);
  await start(page);

  // The works (a factory, a mill, a mine or a port), by a tap on the building.
  await tapPlace(page, info, WORKS);
  await inside(page, "works");
  await expectRoomFills(page, info);
  await expect(page.getByTestId("place-panel")).toHaveCount(0);
  expect(await probe(page, (w) => w.__interior?.hotspots ?? [])).toEqual(expect.arrayContaining(["shop_floor", "works_gate"]));
  await headAt(page, "manager");
  // The floor is worked by day.
  expect((await probe(page, (w) => w.__interior?.people ?? [])).some((p) => p.role === "worker")).toBe(true);
  // The gate: listening at shift change, and the photo with its risk shown.
  const gate = await openHotspot(page, info, "works_gate", { x: 10, y: 10 });
  await expect(gate.getByTestId("verb-verb.listen_at_gate")).toBeVisible();
  await expect(gate.getByTestId("verb-verb.photo_op_gate")).toContainText(/Risk \d+%/);
  await closeSheet(gate);
  // The shop floor: the tour.
  const floor = await openHotspot(page, info, "shop_floor", { x: 5, y: 4 });
  await expect(floor.getByTestId("verb-verb.listen_at_gate")).toHaveCount(0);
  await doVerb(page, floor, "verb.tour_works", /You toured/);
  await closeSheet(page.getByTestId("interior-hotspot"));
  // The manager's desk: a word with whoever the room seats there (small notes 8).
  const office = await openHotspot(page, info, "managers_desk", { x: 1, y: 1 });
  await expect(office.getByTestId("hotspot-talk")).toBeVisible();
  await office.getByTestId("hotspot-talk-open").click();
  const talking = page.getByRole("dialog", { name: /^Talking with / });
  await expect(talking).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(talking).toHaveCount(0, { timeout: 10_000 });
  await leave(page);

  // The clinic, by the town map: walked to and entered on arrival.
  await page.getByTestId("town-map-button").click();
  await expect(page.getByTestId("town-map-overlay")).toBeVisible();
  const hit = page.getByTestId("map-clinic").first();
  await hit.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("town-map-overlay")).toHaveCount(0);
  await inside(page, "clinic");
  await expectRoomFills(page, info);
  expect(await probe(page, (w) => w.__interior?.hotspots ?? [])).toEqual(expect.arrayContaining(["reception", "consulting_room"]));
  await headAt(page, "doctor");
  const door = await openHotspot(page, info, "consulting_room", { x: 5, y: 0 });
  await expect(door.getByTestId("verb-verb.talk_to_head")).toBeVisible();
  await closeSheet(door);
  const desk = await openHotspot(page, info, "reception", { x: 9, y: 3 });
  await doVerb(page, desk, "verb.visit_service", /You looked around/);
  await closeSheet(page.getByTestId("interior-hotspot"));
  await leave(page);
  expect(errors).toEqual([]);
});

test("the school by the Places tab and the business association by a tap: entered on arrival; the head at their office, fundraising with the chair", async ({ page }, info) => {
  test.setTimeout(240_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
  const errors = watchErrors(page);
  await start(page);

  // The school, by the Places tab (walked to and entered: M6 note 6).
  await showPlaces(page);
  await page.getByTestId("spot-school").first().click();
  await inside(page, "school");
  await expectRoomFills(page, info);
  await expect(page.getByTestId("place-panel")).toHaveCount(0);
  expect(await probe(page, (w) => w.__interior?.hotspots ?? [])).toEqual(expect.arrayContaining(["school_notices", "heads_office"]));
  await headAt(page, "head");
  const notices = await openHotspot(page, info, "school_notices", { x: 1, y: 0 });
  await expect(notices.getByTestId("verb-verb.visit_service")).toBeVisible();
  await closeSheet(notices);
  const office = await openHotspot(page, info, "heads_office", { x: 11, y: 0 });
  await doVerb(page, office, "verb.talk_to_head", /You sat down with/);
  await closeSheet(page.getByTestId("interior-hotspot"));
  await leave(page);

  // The business association, by a tap on its building: fundraising with the chair at the chair's desk.
  await tapPlace(page, info, ["business_association"]);
  await inside(page, "business_association");
  await expectRoomFills(page, info);
  expect(await probe(page, (w) => w.__interior?.hotspots ?? [])).toEqual(expect.arrayContaining(["chairs_desk", "members_table"]));
  await headAt(page, "chair");
  const table = await openHotspot(page, info, "members_table", { x: 5, y: 5 });
  await expect(table.getByTestId("hotspot-lobby-talk")).toBeVisible();
  await closeSheet(table);
  const chair = await openHotspot(page, info, "chairs_desk", { x: 5, y: 1 });
  const card = chair.getByTestId("hotspot-action-fundraise");
  await expect(card.getByTestId("verb-talk-with")).toBeVisible();
  const open = card.getByTestId("verb-talk-open");
  await open.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await open.click();
  const box = page.getByTestId("talk-panel");
  await expect(box).toBeVisible({ timeout: 15_000 });
  const topic = box.locator("[data-testid^='talk-topic-choice.fundraise.day']").first();
  await expect(topic).toBeVisible();
  await topic.getByRole("button").first().click();
  await expect(box.getByTestId("talk-outcome")).toBeVisible({ timeout: 15_000 });
  await page.keyboard.press("Escape");
  await expect(box).toHaveCount(0, { timeout: 10_000 });
  await expect(page.getByTestId("interior")).toBeVisible();
  expect(errors).toEqual([]);
});

test.describe("on a 390 × 844 phone at 2×", () => {
  test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });

  test("each of the four rooms fills the width, and every hotspot shown is reached by a tap on its tile", async ({ page }, info) => {
    test.skip(info.project.name !== "phone", "the phone's rooms");
    test.setTimeout(300_000);
    await page.emulateMedia({ reducedMotion: "reduce" });
    const errors = watchErrors(page);
    await start(page);
    const tiles: Record<string, Record<string, { x: number; y: number }>> = {
      works: { clocking_board: { x: 11, y: 0 }, shop_floor: { x: 5, y: 4 }, works_gate: { x: 10, y: 10 }, managers_desk: { x: 1, y: 1 }, stewards_corner: { x: 1, y: 6 } },
      clinic: { waiting_list: { x: 1, y: 0 }, consulting_room: { x: 5, y: 0 }, reception: { x: 9, y: 3 } },
      school: { school_lectern: { x: 8, y: 1 }, school_notices: { x: 1, y: 0 }, heads_office: { x: 11, y: 0 } },
      business_association: { chairs_desk: { x: 5, y: 1 }, members_table: { x: 5, y: 5 } },
    };
    for (const [recipe, spots] of Object.entries(tiles)) {
      const pocket = await showPlaces(page);
      const kinds = recipe === "works" ? WORKS : [recipe];
      const spot = pocket.locator(kinds.map((k) => `[data-testid='spot-${k}']`).join(", ")).first();
      await spot.click();
      await inside(page, recipe);
      await expectRoomFills(page, info);
      if (SCREENS) {
        mkdirSync(SCREENS, { recursive: true });
        await page.waitForTimeout(400);
        await page.screenshot({ path: `${SCREENS}/${recipe}.png` });
      }
      const shown = await probe(page, (w) => w.__interior?.hotspots ?? []);
      expect(shown.length, recipe).toBeGreaterThan(0);
      for (const id of shown) {
        const t = spots[id];
        expect(t, `${recipe}: ${id} has a tile here`).toBeDefined();
        if (!t) continue;
        const sheet = await openHotspot(page, info, id, t);
        await closeSheet(sheet);
      }
      await leave(page);
    }
    expect(errors).toEqual([]);
  });
});
