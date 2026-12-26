import { mkdirSync } from "node:fs";
import { expect, test } from "./csp";
import type { Page, TestInfo } from "@playwright/test";
import { pocketMenu, showPlaces } from "./pocket";
import { streetDrawn } from "./street";

// Round 9's interiors (DEC-088): the news office, the party office, the
// community centre and the union hall. Walked to (a tap on the building, the
// town map, the Places tab: M6 note 6), each is entered on arrival and shows
// its hotspots; a verb from a hotspot works (the press at the editor's desk,
// fundraising with the chair, the public meeting at the lectern, the talk at
// the tea urn); quick mode keeps the panel. Someone whose time here runs out
// during a conversation stays for it and walks out after (M6 note 7).
// INTERIOR_SCREENS=<dir> saves the phone screenshots (390×844).
const SCREENS = process.env.INTERIOR_SCREENS ?? "";
const KINDS = ["news_office", "party_office", "community_centre", "union_hall"] as const;

interface RoomPerson {
  key: string;
  spot: string | null;
  role: string;
  extra: boolean;
  label: string | null;
  marker?: string;
  x: number;
  y: number;
}
interface Probes {
  __townStreet?: {
    view: {
      map: { buildings: { index: number; x: number; y: number; w: number; h: number; front: number; place: number | null; kind: string }[] };
      centreOn(x: number, y: number): void;
      toScreen(x: number, y: number): { x: number; y: number };
    };
  } | null;
  __interior?: {
    view: {
      talking: string | null;
      lookOf(key: string): number | null;
      room: { door: { x: number; y: number }; w: number; h: number; cols: number; rows: number; floor: { x: number; y: number } };
      toScreen(px: number, py: number): { x: number; y: number };
      crowd: { walkers: Map<string, { key: string; x: number; y: number; leaving: boolean }> };
      setPeople(people: RoomPerson[], animate?: boolean): void;
      tileToScreen(t: { x: number; y: number }): { x: number; y: number };
      wake(): void;
      scene: {
        player: { x: number; y: number };
        inside(x: number, y: number): boolean;
        passable(x: number, y: number): boolean;
        route(t: { x: number; y: number }): unknown[] | null;
        place(t: { x: number; y: number }, dir: string): void;
      };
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

/** A new game in a town with all four places (the first of a few seeds that has them: worlds move with worldgen).
 * 20260 first since audit fixes 4 and 7 (2026-12-02): in 4242 the party office's crowd no longer had anyone out on
 * the floor to stand beside. 4242 first again since industries 2 (2026-12-03), which moved 20260's crowd the same way. */
async function start(page: Page) {
  for (const seed of ["4242", "20260", "7", "11", "13"]) {
    await page.goto("./");
    await page.getByPlaceholder("e.g. 20260").fill(seed);
    await page.getByRole("button", { name: "Begin", exact: true }).click();
    await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
    await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
    const kinds = await probe(page, (w) => w.__townStreet?.view.map.buildings.filter((b) => b.place !== null).map((b) => b.kind) ?? []);
    if (KINDS.every((k) => kinds.includes(k))) return seed;
  }
  throw new Error("no seed with all four places");
}

/** Look at a place's building and tap it (a finger on phones, the mouse on desktop): the player walks to its door and goes in. */
async function tapPlace(page: Page, info: TestInfo, kind: string) {
  const target = await page.evaluate((k) => {
    const v = (window as unknown as Probes).__townStreet?.view;
    const b = v?.map.buildings.find((x) => x.kind === k && x.place !== null);
    if (!v || !b) return null;
    v.centreOn(b.x + b.w / 2, b.y + b.h / 2);
    return v.toScreen(b.x + b.w / 2, b.y + b.h / 2);
  }, kind);
  expect(target, kind).not.toBeNull();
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

const inside = (page: Page, kind: string) => expect(page.locator(`[data-testid='interior'][data-recipe='interior.${kind}'][data-ready='1']`)).toBeVisible({ timeout: 60_000 });

/** Open a hotspot's sheet by a tap on its tile (the player walks to its stand). */
async function useHotspot(page: Page, info: TestInfo, id: string, tile: { x: number; y: number }) {
  await expect.poll(() => probe(page, (w) => w.__interior?.hotspots ?? [])).toContain(id);
  // Its marker is always shown, whoever's name tag is near (a hotspot is never crowded out).
  await expect(page.locator(`.interior-stage .interior-spot-tag[data-hotspot='${id}']`)).toBeVisible();
  const sheet = page.getByTestId("interior-hotspot");
  // A tap on the tile opens it, even where a figure or a name tag lies over it.
  await tapTile(page, info, tile);
  await expect(sheet).toHaveAttribute("data-hotspot", id, { timeout: 15_000 });
  return sheet;
}

/**
 * A room's labels read (M6 checklist, "Interiors: crowded rooms on a phone"): every hotspot shows its name; a
 * person's name shows only within about two tiles of the player (or for whoever they stand by), everyone else
 * shows an icon; no label lies over a name.
 */
async function expectLegibleLabels(page: Page) {
  await page.waitForTimeout(300);
  const out = await page.evaluate(() => {
    const i = (window as unknown as Probes).__interior;
    const player = i?.view.scene.player ?? { x: 0, y: 0 };
    const at = new Map((i?.people ?? []).map((p) => [p.key, p]));
    const els = [...document.querySelectorAll<HTMLElement>(".interior-stage .hub-label")].filter((e) => e.style.display !== "none" && e.offsetParent !== null);
    const labels = els.map((e) => {
      const r = e.getBoundingClientRect();
      const icon = e.classList.contains("interior-tag-icon");
      const person = e.dataset.person ?? null;
      const p = person ? at.get(person) : undefined;
      return {
        what: e.dataset.hotspot ?? person ?? "door",
        name: !icon,
        spotText: e.dataset.hotspot ? [e.textContent ?? "", e.dataset.name ?? ""] : null,
        far: p ? Math.max(Math.abs(p.x - player.x), Math.abs(p.y - player.y)) > 2 && !e.classList.contains("hub-person-near") : false,
        r: { x: r.x, y: r.y, w: r.width, h: r.height },
      };
    });
    const bad: string[] = [];
    for (const a of labels) {
      if (a.spotText && a.spotText[0] !== a.spotText[1]) bad.push(`hotspot ${a.what} shows "${a.spotText[0]}"`);
      if (a.far && a.name) bad.push(`${a.what} named from afar`);
      for (const b of labels) {
        if (a === b || !(a.name || b.name)) continue;
        const o = a.r.x < b.r.x + b.r.w - 0.5 && b.r.x < a.r.x + a.r.w - 0.5 && a.r.y < b.r.y + b.r.h - 0.5 && b.r.y < a.r.y + a.r.h - 0.5;
        if (o && a.what < b.what) bad.push(`${a.what} over ${b.what}`);
      }
    }
    return { bad, icons: labels.filter((l) => !l.name).length, names: labels.filter((l) => l.name && !l.spotText).length };
  });
  expect(out.bad).toEqual([]);
  return out;
}

/**
 * Two kinds of icon told apart at a glance by shape (M6 checklist, "Interiors: two kinds of icon"): someone
 * with something for the player (the "!" marker) shows the "!" bubble; anyone else a small round dot. Each is
 * named for screen readers and keeps a 44 px target. Returns how many of each are shown.
 */
async function expectIconKinds(page: Page) {
  const icons = await page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>(".interior-stage .hub-person-tag.interior-tag-icon")]
      .filter((e) => e.style.display !== "none")
      .map((e) => {
        const r = e.getBoundingClientRect();
        const after = getComputedStyle(e, "::after");
        return {
          who: e.dataset.person ?? "",
          marker: e.dataset.marker ?? "",
          icon: e.dataset.icon ?? "",
          name: e.getAttribute("aria-label") ?? "",
          w: r.width,
          h: r.height,
          round: getComputedStyle(e).borderRadius === "50%",
          glyph: [...e.querySelectorAll<HTMLElement>(".hub-tag-mark")].some((m) => m.offsetParent !== null),
          target: [parseFloat(after.width), parseFloat(after.height)],
        };
      }),
  );
  const bad: string[] = [];
  for (const i of icons) {
    const want = i.marker === "news" ? "alert" : "dot";
    if (i.icon !== want) bad.push(`${i.who}: ${i.marker} shows ${i.icon}`);
    if (!i.name) bad.push(`${i.who}: no accessible name`);
    if (i.target[0] !== 44 || i.target[1] !== 44) bad.push(`${i.who}: target ${i.target.join("x")}`);
    if (want === "dot" && (!i.round || i.glyph || Math.abs(i.w - i.h) > 0.5)) bad.push(`${i.who}: a dot that is not a plain round dot`);
    if (want === "alert" && (i.round || !i.glyph)) bad.push(`${i.who}: a "!" without its bubble`);
  }
  const dots = icons.filter((i) => i.icon === "dot");
  const alerts = icons.filter((i) => i.icon === "alert");
  // Different sizes too: the dot is smaller each way than the "!".
  for (const d of dots) for (const a of alerts) if (!(d.w < a.w && d.h < a.h)) bad.push(`${d.who}'s dot is not smaller than ${a.who}'s "!"`);
  expect(bad).toEqual([]);
  return { dots: dots.length, alerts: alerts.length };
}

/**
 * The room fills the view (M6 checklist, "Interiors: the room fills the phone"): on a phone, edge to edge
 * (the frame beside the walls may be cropped, never the floor or the walls); on a desktop, at most four CSS
 * px per art pixel. A tap's hit-test and the labels use the same scale as the drawing (`toScreen`).
 */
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

async function leave(page: Page) {
  await page.getByTestId("interior-leave").click();
  await expect(page.getByTestId("interior")).toHaveCount(0, { timeout: 15_000 });
}

async function shot(page: Page, info: TestInfo, name: string) {
  if (!SCREENS || info.project.name !== "phone") return;
  mkdirSync(SCREENS, { recursive: true });
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${SCREENS}/${name}.png` });
}

/** A conversation had with someone at a hotspot (the verb's choice), to its outcome. */
async function haveIt(page: Page, sheet: ReturnType<Page["getByTestId"]>, action: string, choice: string) {
  const card = sheet.getByTestId(`hotspot-action-${action}`);
  await expect(card.getByTestId("verb-talk-with")).toBeVisible();
  const open = card.getByTestId("verb-talk-open");
  await open.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await open.click();
  const box = page.getByTestId("talk-panel");
  await expect(box).toBeVisible({ timeout: 15_000 });
  // The verb's choice is offered (with its costs) before it is chosen.
  const topic = box.locator(`[data-testid^='talk-topic-${choice}']`).first();
  await expect(topic).toBeVisible();
  await topic.getByRole("button").first().click();
  if (action === "press") {
    // The interview is a scene (EXCHANGE_SCENES §17): the talk gives way to it; walking out forfeits it.
    const scene = page.getByTestId("scene");
    await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
    await expect(box).toHaveCount(0);
    await scene.getByTestId("scene-x").click();
    await scene.getByTestId("scene-walk-out").click();
    await expect(scene.getByTestId("scene-result")).toBeVisible({ timeout: 15_000 });
    await scene.getByTestId("scene-close").click();
    await expect(scene).toHaveCount(0);
    return;
  }
  await expect(box.getByTestId("talk-outcome")).toBeVisible({ timeout: 15_000 });
  await page.keyboard.press("Escape");
  await expect(box).toHaveCount(0, { timeout: 10_000 });
}

test("the news office and the party office: walked into, their hotspots, the press at the editor's desk, fundraising with the chair", async ({ page }, info) => {
  test.setTimeout(240_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
  const errors = watchErrors(page);
  const seed = await start(page);

  // The news office, by a tap on its building.
  await tapPlace(page, info, "news_office");
  await inside(page, "news_office");
  await expectRoomFills(page, info);
  await expect(page.getByTestId("place-panel")).toHaveCount(0);
  expect(await probe(page, (w) => w.__interior?.hotspots ?? [])).toContain("editor_desk");
  // Whoever heads the paper (the engine says presiding) sits at the editor's desk; the reporters' desks are staffed.
  const ps = await probe(page, (w) => w.__interior?.people ?? []);
  const head = ps.find((p) => p.spot === "editor");
  if (head) expect(head.extra).toBe(false);
  expect(ps.some((p) => p.role === "worker")).toBe(true);
  await shot(page, info, "news_office");
  const desk = await useHotspot(page, info, "editor_desk", { x: 9, y: 1 });
  await expect(desk.getByTestId("hotspot-action-leak_file")).toBeVisible();
  await shot(page, info, "news_office-editor-desk");
  await haveIt(page, desk, "press", "choice.press.");
  await leave(page);

  // The party office, by a tap on its building: fundraising with the chair.
  await tapPlace(page, info, "party_office");
  await inside(page, "party_office");
  await expectRoomFills(page, info);
  expect(await probe(page, (w) => w.__interior?.hotspots ?? [])).toEqual(expect.arrayContaining(["chairs_desk", "canvass_map", "accounts"]));
  await shot(page, info, "party_office");
  // A crowded room on a phone: hotspots named, names only near the player, an icon for everyone else, nothing over a name.
  await expectLegibleLabels(page);
  // Two kinds of icon: the "!" for those with something for the player, a plain dot for everyone else.
  await expectIconKinds(page);
  // Both side by side, set by hand: the engine's "!" is rare (someone with something for the player), so at
  // the start of a game a room usually shows dots only.
  await page.evaluate(() => {
    const i = (window as unknown as Probes).__interior;
    i?.view.setPeople(i.people.map((p, n) => ({ ...p, marker: n % 3 === 0 ? "news" : "talk" })));
  });
  const mixed = await expectIconKinds(page);
  expect(mixed.dots).toBeGreaterThan(0);
  expect(mixed.alerts).toBeGreaterThan(0);
  await shot(page, info, "party_office-icons");
  await page.evaluate(() => {
    const i = (window as unknown as Probes).__interior;
    i?.view.setPeople(i.people);
  });
  // Standing beside someone: their name shows.
  const beside = await page.evaluate(() => {
    const i = (window as unknown as Probes).__interior;
    if (!i) return null;
    const v = i.view;
    // Someone out on the floor (not behind a desk), more than two tiles from the door: a tile beside them the player can walk to.
    const door = v.room.door;
    for (const p of i.people.filter((x) => !x.extra && x.label && x.y >= 3 && Math.max(Math.abs(x.x - door.x), Math.abs(x.y - door.y)) > 3)) {
      for (const [dx, dy] of [[0, 1], [-1, 0], [1, 0], [0, -1]] as const) {
        const t = { x: p.x + dx, y: p.y + dy };
        if (!v.scene.inside(t.x, t.y) || !v.scene.passable(t.x, t.y) || !v.scene.route(t)) continue;
        v.scene.place(t, "up");
        v.wake();
        return { key: p.key, path: "crowd" };
      }
    }
    // Nobody out on the floor that the player can reach (worlds move with worldgen: three seeds have lost theirs,
    // and after the broker and press merges 4242's office was so full the crowd rang the door, until small notes 6
    // (2026-12-08) kept the door and a way in clear): set the room by hand, as the icons above are, with one of
    // them out on the floor, and stand beside them. Kept as a fallback; which path ran is annotated.
    const who = i.people.find((x) => !x.extra && x.label);
    if (!who) return null;
    v.setPeople([]);
    const free = (x: number, y: number) => v.scene.inside(x, y) && v.scene.passable(x, y) && v.scene.route({ x, y }) !== null;
    for (let y = 3; y < v.room.rows - 1; y++) {
      for (let x = 0; x < v.room.cols; x++) {
        if (Math.max(Math.abs(x - door.x), Math.abs(y - door.y)) <= 3 || !free(x, y) || !free(x, y + 1)) continue;
        v.setPeople([{ ...who, x, y }]);
        if (!free(x, y + 1)) continue;
        v.scene.place({ x, y: y + 1 }, "up");
        v.wake();
        return { key: who.key, path: "by hand" };
      }
    }
    return null;
  });
  expect(beside, "someone to stand beside").not.toBeNull();
  info.annotations.push({ type: "beside", description: `${seed}: ${beside?.path ?? "none"}` });
  const tag = page.locator(`.interior-stage .hub-person-tag[data-person='${beside?.key}']`);
  await expect(tag).toHaveClass(/hub-person-near/);
  await expect(tag).not.toHaveClass(/interior-tag-icon/);
  await expect(tag.locator(".hub-tag-name")).toBeVisible();
  await expectLegibleLabels(page);
  await shot(page, info, "party_office-beside");
  const chair = await useHotspot(page, info, "chairs_desk", { x: 5, y: 1 });
  await haveIt(page, chair, "fundraise", "choice.fundraise.day");
  // The accounts: the dip into the funds, with its risk shown before it is chosen.
  const books = await useHotspot(page, info, "accounts", { x: 10, y: 0 });
  await expect(books.getByTestId("form-dip_funds").getByTestId("risk-line")).toBeVisible();
  await books.getByRole("button", { name: "Close" }).click();
  await leave(page);
  expect(errors).toEqual([]);
});

test("the community centre by the town map and the union hall by the Places tab: entered on arrival; the public meeting at the lectern, the talk at the tea urn", async ({ page }, info) => {
  test.setTimeout(240_000);
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
  const errors = watchErrors(page);
  await start(page);

  // The town map: the community centre, walked to and entered on arrival (note 6), not its menu.
  await page.getByTestId("town-map-button").click();
  await expect(page.getByTestId("town-map-overlay")).toBeVisible();
  const hit = page.getByTestId("map-community_centre").first();
  await hit.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("town-map-overlay")).toHaveCount(0);
  await inside(page, "community_centre");
  await expectRoomFills(page, info);
  await expect(page.getByTestId("place-panel")).toHaveCount(0);
  await shot(page, info, "community_centre");
  // The lectern: the meeting room, where a public meeting is held (and today's events here are listed).
  const lectern = await useHotspot(page, info, "lectern", { x: 7, y: 1 });
  const form = lectern.getByTestId("hotspot-action-town_hall").getByTestId("form-town_hall");
  await expect(form.getByTestId("tradeoff")).toBeVisible();
  await form.getByRole("button").last().click();
  // The meeting is a scene (EXCHANGE_SCENES §17): the floor asks; walking out forfeits it, and the player is
  // still inside.
  const scene = page.getByTestId("scene");
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 20_000 });
  await expect(scene).toHaveAttribute("data-layout", "crowd");
  await scene.getByTestId("scene-x").click();
  await scene.getByTestId("scene-walk-out").click();
  // The room's reaction to the question left hanging, then how it ended.
  await expect(scene).toHaveAttribute("data-phase", "done", { timeout: 15_000 });
  const more = scene.getByTestId("scene-continue");
  if ((await more.count()) > 0) await more.click();
  await expect(scene.getByTestId("scene-result")).toBeVisible({ timeout: 15_000 });
  await scene.getByTestId("scene-close").click();
  await expect(scene).toHaveCount(0);
  await expect(page.getByTestId("interior")).toBeVisible();
  if ((await lectern.count()) > 0) await lectern.getByRole("button", { name: "Close" }).click();
  await expect(lectern).toHaveCount(0);
  await leave(page);

  // The Places tab: the union hall is walked to and entered (note 6).
  await showPlaces(page);
  await page.getByTestId("spot-union_hall").first().click();
  await inside(page, "union_hall");
  await expectRoomFills(page, info);
  await expect(page.getByTestId("place-panel")).toHaveCount(0);
  expect(await probe(page, (w) => w.__interior?.hotspots ?? [])).toEqual(expect.arrayContaining(["stewards_table", "tea_urn"]));
  await shot(page, info, "union_hall");
  const table = await useHotspot(page, info, "stewards_table", { x: 5, y: 1 });
  await expect(table.getByTestId("hotspot-lobby-talk")).toBeVisible();
  await table.getByRole("button", { name: "Close" }).click();
  await expect(table).toHaveCount(0);
  // The tea urn: what people are saying, read in the place's panel over the room.
  const urn = await useHotspot(page, info, "tea_urn", { x: 10, y: 0 });
  await urn.getByTestId("hotspot-service-overheard").getByRole("button").click();
  await expect(page.getByTestId("place-panel").getByTestId("overheard")).toBeVisible({ timeout: 15_000 });
  expect(errors).toEqual([]);
});

test("quick mode keeps the panel: the Places tab opens it, and the room's List button does too", async ({ page }) => {
  test.setTimeout(180_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await start(page);
  // In the room, the List button opens the place's panel over it (DEC-051).
  await showPlaces(page);
  await page.getByTestId("spot-news_office").first().click();
  await inside(page, "news_office");
  await page.getByTestId("interior-list").click();
  await expect(page.getByTestId("place-panel").getByTestId("you-are-here-panel")).toBeVisible({ timeout: 15_000 });
  await page.getByTestId("place-panel").getByRole("button", { name: "Close" }).click();
  await leave(page);
  // Quick mode on (the ⋯ menu): the Places tab opens the panel, no room.
  const menu = await pocketMenu(page);
  await menu.getByTestId("quick-mode").click();
  await showPlaces(page);
  await page.getByTestId("spot-party_office").first().click();
  await expect(page.getByTestId("place-panel").getByRole("heading", { name: /Party office|office/i })).toBeVisible({ timeout: 15_000 });
  await expect(page.getByTestId("interior")).toHaveCount(0);
  // Remembered on this device.
  expect(await page.evaluate(() => localStorage.getItem("mandate.quickMode"))).toBe("1");
});

test("leaving a conversation: someone whose time here ran out stays for it, then walks out of the door", async ({ page }) => {
  test.setTimeout(180_000);
  const errors = watchErrors(page);
  await start(page);
  await showPlaces(page);
  await page.getByTestId("spot-news_office").first().click();
  await inside(page, "news_office");
  // Someone the engine says is here, to talk to.
  const someone = (await probe(page, (w) => w.__interior?.people ?? [])).find((p) => !p.extra && p.label);
  expect(someone, "someone at the paper").toBeDefined();
  if (!someone) return;
  // Their name tag (a seated editor's tile is under their desk): the player walks up to them and they talk.
  await page.locator(`.interior-stage [data-person='${someone.key}']`).click();
  const talk = page.getByTestId("talk-panel");
  await expect(talk).toBeVisible({ timeout: 15_000 });
  await expect.poll(() => probe(page, (w) => w.__interior?.view.talking ?? null)).toBe(someone.key);
  // The engine's next view while they talk (as after a half slot): their routine has taken them elsewhere.
  await page.evaluate((key) => {
    const i = (window as unknown as Probes).__interior;
    i?.view.setPeople(i.people.filter((p) => p.key !== key), true);
  }, someone.key);
  // They stay for the conversation: still shown, nobody walking.
  expect(await page.evaluate((key) => (window as unknown as Probes).__interior?.view.lookOf(key) ?? null, someone.key)).not.toBeNull();
  expect(await probe(page, (w) => w.__interior?.view.crowd.walkers.size ?? -1)).toBe(0);
  // The conversation ends: they walk towards the door and out.
  await page.keyboard.press("Escape");
  await expect(talk).toHaveCount(0);
  const walker = () => page.evaluate((key) => {
    const w = [...((window as unknown as Probes).__interior?.view.crowd.walkers.values() ?? [])].find((x) => x.key === key);
    return w ? { leaving: w.leaving, x: w.x, y: w.y } : null;
  }, someone.key);
  await expect.poll(async () => (await walker())?.leaving ?? false, { timeout: 5_000 }).toBe(true);
  const door = await probe(page, (w) => w.__interior?.view.room.door ?? { x: 0, y: 0 });
  const d0 = Math.abs(someone.x - door.x) + Math.abs(someone.y - door.y);
  await expect.poll(async () => {
    const w = await walker();
    return w ? Math.abs(w.x - door.x) + Math.abs(w.y - door.y) : 0;
  }).toBeLessThan(d0);
  await expect.poll(walker, { timeout: 20_000 }).toBeNull();
  expect(await page.evaluate((key) => (window as unknown as Probes).__interior?.view.lookOf(key), someone.key)).toBeNull();
  expect(errors).toEqual([]);
});
