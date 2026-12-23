import { expect, test, type Page } from "@playwright/test";
import { openPocket } from "./pocket";

// Keyboard walking on the street (desktop; owner, 2026-11-19): the street
// takes focus in the Tab order (after the skip link, before the bar); with
// it, arrows and WASD walk the player over walkable ground, Shift hurries, the
// camera follows and the "where you are" label follows the ground underfoot.
// At a place's door a hint says "Enter: <place>", and Enter goes in: the same
// command as a tap (the place panel opens). Keys do nothing while the focus is
// in the pocket. DEC-051: the canvas's name points keyboard users to the
// arrows, Enter and the Places tab.

test.skip(({ isMobile }) => isMobile, "keyboard walking is for desktop");

interface Building {
  index: number;
  front: number;
  place: number | null;
  kind: string;
  home: boolean;
}
interface Probes {
  __townStreet?: {
    view: {
      map: { width: number; buildings: Building[]; district: ArrayLike<number>; districts: { id: number }[] };
      scene: {
        player: { x: number; y: number };
        playerCell: number;
        doorHere: number | null;
        grid: { cost: ArrayLike<number> };
        placePlayer(cell: number): void;
        setStanding(people: readonly { key: string; variant: number }[]): void;
      };
      wake(): void;
      walkedByKeys: boolean;
    };
  } | null;
}

const start = async (page: Page, seed: string) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
};

const street = (page: Page) => page.locator(".town-street-stage canvas");
const player = (page: Page) => page.evaluate(() => {
  const p = (window as unknown as Probes).__townStreet?.view.scene.player;
  return p ? { x: p.x, y: p.y } : { x: NaN, y: NaN };
});

/** Focus the street the way a keyboard user does: the skip link, then the street. */
const tabToStreet = async (page: Page) => {
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press("Tab");
  await expect(page.getByTestId("skip-to-places")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(street(page)).toBeFocused();
};

/** A border between two neighbourhoods on an open row: two cells of one (`from`, from `at`), then two of the other (`to`).
 *  `awayFromHome`: one whose far side is not home's neighbourhood. */
const findBorder = async (page: Page, awayFromHome = false, notFrom: number | null = null) => {
  const border = await page.evaluate(([away, skip]) => {
    const v = (window as unknown as Probes).__townStreet?.view;
    if (!v) return null;
    const { width: W, district, districts } = v.map;
    const cost = v.scene.grid.cost;
    const hood = (i: number) => districts[district[i] ?? -1]?.id ?? null;
    const open = (i: number) => (cost[i] ?? 0) > 0;
    const home = v.map.buildings.find((b) => b.home);
    const homeHood = home ? hood(home.front) : null;
    for (let i = 0; i < cost.length - 4; i++) {
      if (i % W > W - 5 || [0, 1, 2, 3].some((k) => !open(i + k))) continue;
      const a = hood(i);
      const b = hood(i + 2);
      if (away && b === homeHood) continue;
      if (skip !== null && a === skip) continue;
      if (a !== null && b !== null && a !== b && hood(i + 1) === a && hood(i + 3) === b) return { at: i, from: a, to: b };
    }
    return null;
  }, [awayFromHome, notFrom] as const);
  expect(border).not.toBeNull();
  return border as { at: number; from: number; to: number };
};

/** Hold ArrowRight from `cell` until the player is two cells on (checked every frame in the page, so the walk does not run on). */
const walkRightPast = async (page: Page, cell: number) => {
  await page.keyboard.down("ArrowRight");
  await page.waitForFunction((c) => ((window as unknown as Probes).__townStreet?.view.scene.playerCell ?? 0) >= c + 2, cell, { timeout: 5000 });
  await page.keyboard.up("ArrowRight");
};

/** The street has sent the engine where a walk by the keys came to rest (it clears `walkedByKeys` when it does). */
const restMoveSent = (page: Page) =>
  page.waitForFunction(() => (window as unknown as Probes).__townStreet?.view.walkedByKeys === false, null, { timeout: 10_000 });

/** Wait (per frame, in the page) until the player is `tiles` from `from`. */
const walkedFrom = (page: Page, from: { x: number; y: number }, tiles: number) =>
  page.waitForFunction(
    ([x, y, d]) => {
      const p = (window as unknown as Probes).__townStreet?.view.scene.player;
      return !!p && Math.hypot(p.x - x, p.y - y) > d;
    },
    [from.x, from.y, tiles] as const,
    { timeout: 5000 },
  );

/** Stand the player at a cell (the probe), as if they had walked there. */
const standAt = (page: Page, cell: number) =>
  page.evaluate((c) => {
    const v = (window as unknown as Probes).__townStreet?.view;
    v?.scene.placePlayer(c);
    v?.wake();
  }, cell);

test("the street is in the Tab order, named for keyboard users, with a focus ring; Tab still reaches the bar", async ({ page }) => {
  await start(page, "4242");
  const canvas = street(page);
  await expect(canvas).toHaveAttribute("tabindex", "0");
  await expect(canvas).toHaveAttribute("aria-label", /arrow keys.*Enter.*Places tab/);
  await tabToStreet(page);
  await expect(canvas).toHaveCSS("outline-style", "solid");
  // On to the bar, in its order, and back.
  await page.keyboard.press("Tab");
  await expect(page.getByTestId("town-map-button")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByTestId("pocket-button")).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Shift+Tab");
  await expect(canvas).toBeFocused();
});

test("held arrows walk the player; the camera follows and the zone label changes across a border", async ({ page }) => {
  await start(page, "4242");
  await tabToStreet(page);
  // From the start (at home), at least one way is open: hold its key until the player has walked half a tile. A held
  // key walks by the frames' time, so the hold ends on the walk, not on the clock (a slow machine draws fewer frames).
  const way = await page.evaluate((keys) => {
    const v = (window as unknown as Probes).__townStreet?.view;
    if (!v) return null;
    const W = v.map.width;
    const cost = v.scene.grid.cost;
    const c = v.scene.playerCell;
    const [x, y] = [c % W, Math.floor(c / W)];
    const k = keys.find(([, dx, dy]) => x + dx >= 0 && x + dx < W && y + dy >= 0 && (cost[(y + dy) * W + x + dx] ?? 0) > 0);
    return k ? k[0] : null;
  }, [["ArrowDown", 0, 1], ["ArrowRight", 1, 0], ["ArrowLeft", -1, 0], ["ArrowUp", 0, -1]] as [string, number, number][]);
  expect(way).not.toBeNull();
  const from = await player(page);
  await page.keyboard.down(way as string);
  await walkedFrom(page, from, 0.5);
  await page.keyboard.up(way as string);
  // The camera follows: the player stays well inside the street.
  const box = await page.locator(".town-street-stage").boundingBox();
  const onScreen = await page.evaluate(() => {
    const v = (window as unknown as { __townStreet: { view: { scene: { player: { x: number; y: number } }; toScreen(x: number, y: number): { x: number; y: number } } } }).__townStreet.view;
    return v.toScreen(v.scene.player.x, v.scene.player.y);
  });
  expect(onScreen.x).toBeGreaterThan(40);
  expect(onScreen.x).toBeLessThan((box?.width ?? 0) - 40);
  expect(onScreen.y).toBeGreaterThan(40);
  expect(onScreen.y).toBeLessThan((box?.height ?? 0) - 40);

  // A border between two neighbourhoods on an open row, leading out of home's: stand on one side, walk right across it.
  const border = await findBorder(page, true);
  await standAt(page, border.at);
  const zone = page.getByTestId("where-zone");
  await expect.poll(() => page.evaluate((c) => (window as unknown as Probes).__townStreet?.view.scene.playerCell === c, border.at)).toBe(true);
  // The label reads the ground underfoot a few times a second: wait until it names this side of the border.
  await expect(zone).toHaveAttribute("data-hood", String(border.from));
  const before = ((await zone.textContent()) ?? "").trim();
  await walkRightPast(page, border.at);
  await expect(zone).toHaveAttribute("data-hood", String(border.to));
  await expect(zone).not.toHaveText(before);
  const now = ((await zone.textContent()) ?? "").trim();
  await expect(page.getByTestId("where-announce")).toContainText(now);

  // Having stopped there, the pocket and the label agree (owner, 2026-11-25: the two disagreed after a walk by
  // keys): out of home's neighbourhood, the player is on the new one's streets. The street sends the engine there
  // once the walk has come to rest (the rest rule); the pocket names where the engine has the player once it answers.
  // (Set aside as flaky on CI, M6_CHECKLIST note 25: the engine's late answer to an earlier move stood the player
  // back across the border; fixed by the street's `ownMove`, 2026-12-02.)
  await restMoveSent(page);
  await openPocket(page);
  await expect(page.getByTestId("pocket-location")).toContainText(now, { timeout: 10_000 });
  await expect(zone).toHaveAttribute("data-hood", String(border.to));
});

// The street moves the engine to the neighbourhood a walk by the keys comes to rest in. On a slow machine the engine's
// answer could come after the player had walked on, and it stood them back on the streets they had left (the flake in
// the test above on CI, 2026-12-02). Walk on as soon as the move is sent: the player stays where they walked, and the
// engine follows them there.
test("walking on before the engine answers a walk come to rest: the player stays where they walked", async ({ page }) => {
  await start(page, "4242");
  await tabToStreet(page);
  // Not a border out of the neighborhood the engine has the player in: resting there is no move (since the
  // law-impact and elections tuning, 2026-12-15, seed 4242 starts on the first border's near side).
  const engineHood = Number(await page.getByTestId("where-zone").getAttribute("data-hood"));
  const border = await findBorder(page, false, engineHood);
  // Stood on one side as if walked there by the keys: at rest, the street sends the engine there.
  await page.evaluate((c) => {
    const v = (window as unknown as Probes).__townStreet?.view;
    if (!v) return;
    v.scene.placePlayer(c);
    v.walkedByKeys = true;
    v.wake();
  }, border.at);
  await restMoveSent(page);
  // At once across the border, while the engine works.
  await walkRightPast(page, border.at);
  // At rest there, the street moves the engine again, which it does only once the first move is answered (one
  // command at a time): by then the answer has had its chance to move the player.
  await restMoveSent(page);
  const hood = await page.evaluate(() => {
    const v = (window as unknown as Probes).__townStreet?.view;
    return v ? (v.map.districts[v.map.district[v.scene.playerCell] ?? -1]?.id ?? null) : null;
  });
  expect(hood).toBe(border.to);
  await expect(page.getByTestId("where-zone")).toHaveAttribute("data-hood", String(border.to));
  // Seed 4242's first border leads out of a neighborhood with a hidden place, found on the way in (2026-12-23): the
  // street is drawn anew mid-walk, and the keys still have it.
  await expect(street(page)).toBeFocused();
});

// Set aside after the pocket rework (2026-11-25) as flaky on CI; restored 2026-12-08 (M6_CHECKLIST note 25,
// progress/2026-12-08-small-notes-5.md).
test("walk up to a door: a hint says Enter and the place; Enter goes in and the place panel opens", async ({ page }) => {
  await start(page, "4242");
  // A place with something to do whose door has two open cells to its left on the same row.
  const spot = await page.evaluate(() => {
    const v = (window as unknown as Probes).__townStreet?.view;
    if (!v) return null;
    const W = v.map.width;
    const cost = v.scene.grid.cost;
    const open = (i: number) => (cost[i] ?? 0) > 0 && i % W !== W - 1;
    // Places that open their panel at the door (the chamber, the town hall, the diner, round 9's and round 10's four are walked into: e2e/interiors*.spec.ts).
    const active = ["market", "hotel", "park", "farm", "university", "tech_campus"];
    const fronts = new Set(v.map.buildings.map((b) => b.front));
    const b = v.map.buildings.find((x) => x.place !== null && active.includes(x.kind) && x.front % W >= 2 && open(x.front - 1) && open(x.front - 2) && !fronts.has(x.front - 1) && !fronts.has(x.front - 2));
    return b ? { front: b.front, index: b.index } : null;
  });
  expect(spot).not.toBeNull();
  if (!spot) return;
  await tabToStreet(page);
  // Nobody standing in the street for this one: someone stood beside the door takes Enter first (the talk hook),
  // and the hint then names them, not the place.
  await page.evaluate(() => (window as unknown as Probes).__townStreet?.view.scene.setStanding([]));
  await standAt(page, spot.front - 2);
  const hint = page.locator(".hub-door-hint");
  await expect(hint).toBeHidden();
  // Short presses until the hint shows (each walks a few tenths of a tile).
  for (let k = 0; k < 20 && !(await hint.isVisible()); k++) {
    // (The street's people are listed again as time passes: keep it clear.)
    await page.evaluate(() => (window as unknown as Probes).__townStreet?.view.scene.setStanding([]));
    await page.keyboard.down("ArrowRight");
    await page.waitForTimeout(50);
    await page.keyboard.up("ArrowRight");
    await page.waitForTimeout(50);
  }
  await page.evaluate(() => (window as unknown as Probes).__townStreet?.view.scene.setStanding([]));
  await expect(hint).toBeVisible();
  await expect(hint).toHaveText(/^Enter: .+/);
  const name = ((await hint.textContent()) ?? "").replace(/^Enter: /, "");
  await expect(page.getByTestId("door-announce")).toHaveText(`Enter: ${name}`);
  expect(await page.evaluate(() => (window as unknown as Probes).__townStreet?.view.scene.doorHere)).toBe(spot.index);
  await page.keyboard.press("Enter");
  const panel = page.getByTestId("place-panel");
  await expect(panel.locator("#place-title")).toContainText(name);
  await expect(page.getByTestId("where-place")).toContainText(name);
});

test("keys do nothing while the focus is in the pocket", async ({ page }) => {
  await start(page, "4242");
  const pocket = await openPocket(page, "people");
  await pocket.getByTestId("notebook-tab-people").focus();
  const a = await player(page);
  await page.keyboard.down("ArrowRight");
  await page.waitForTimeout(300);
  await page.keyboard.up("ArrowRight");
  await expect(pocket.getByTestId("notebook-tab-places")).toBeFocused();
  await page.keyboard.press("d");
  await page.keyboard.press("s");
  const b = await player(page);
  expect(b).toEqual(a);
});
