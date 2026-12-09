import { expect, test, type Page } from "@playwright/test";

// Screenshots of small notes 9 for review, at a phone's width (390 px, scale
// 2): the town's pitch (goals and chalk on the grass beside the park the
// club plays at, `TownPlaceStateView.pitch`) on the street, and on the town
// map (whole, then zoomed to it). Not a check: runs only with SHOTS=<dir>, on
// the phone project.

const dir = process.env.SHOTS;
test.skip(!dir, "screenshots only with SHOTS=<dir>");
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });

interface Pitch {
  x: number;
  y: number;
  w: number;
  h: number;
}
interface Probes {
  __townStreet?: { view: { map: { pitches?: Pitch[] }; centreOn(x: number, y: number): void } } | null;
  __townMap?: {
    px: number;
    view: {
      zoomBy(f: number): void;
      camera: { state: { x: number; y: number }; clampCentre(x: number, y: number): { x: number; y: number } };
      requestDraw(): void;
    } | null;
  };
}

async function settle(page: Page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined)));
  });
  await page.waitForTimeout(600);
}

test("the pitch beside the park, on the street and the town map, at 390 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phone size");
  test.setTimeout(180_000);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(process.env.SHOT_SEED ?? "31337");
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });

  const pitch = await page.evaluate(() => {
    const v = (window as unknown as Probes).__townStreet?.view;
    const p = v?.map.pitches?.[0];
    if (!v || !p) return null;
    v.centreOn(p.x + p.w / 2, p.y + p.h / 2 + 1);
    return p;
  });
  expect(pitch, "the town has a pitch").not.toBeNull();
  await settle(page);
  await page.screenshot({ path: `${dir}/small-notes-9-pitch-street-390.png` });

  await page.getByTestId("town-map-button").click();
  await expect.poll(() => page.evaluate(() => (window as unknown as Probes).__townMap?.view != null), { timeout: 30_000 }).toBe(true);
  await settle(page);
  await page.screenshot({ path: `${dir}/small-notes-9-pitch-map-390.png` });
  await page.evaluate(() => (window as unknown as Probes).__townMap?.view?.zoomBy(4));
  await settle(page);
  await page.evaluate((p) => {
    const m = (window as unknown as Probes).__townMap;
    const v = m?.view;
    if (!m || !v || !p) return;
    const c = v.camera.clampCentre(p.x + p.w / 2, p.y + p.h / 2);
    v.camera.state.x = c.x;
    v.camera.state.y = c.y;
    v.requestDraw();
  }, pitch);
  await settle(page);
  await page.screenshot({ path: `${dir}/small-notes-9-pitch-map-zoomed-390.png` });
});
