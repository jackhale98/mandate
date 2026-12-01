import { expect, test, type Page } from "@playwright/test";
import { pocketMenu } from "./pocket";

// Settings (M6 checklist) and quick mode's first-run offer (DEC-088). Under
// browser automation the offer is skipped (the specs take the quick start);
// these tests ask for it ("0" under `mandate.quickOffered`), once per page:
// an answer ("1") stays. Phone screenshots of the offer and the Settings
// screen at 390 × 844 with SETTINGS_SHOTS=<dir>.

const shots = process.env.SETTINGS_SHOTS;
const OFFERED = "mandate.quickOffered";

async function askForOffer(page: Page) {
  await page.addInitScript((key) => {
    try {
      if (localStorage.getItem(key) === null) localStorage.setItem(key, "0");
    } catch {
      // Storage blocked: no offer.
    }
  }, OFFERED);
}

const stored = (page: Page, key: string) => page.evaluate((k) => localStorage.getItem(k), key);

async function settle(page: Page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined)));
  });
}

async function shoot(page: Page, phone: boolean, name: string) {
  if (!shots || !phone) return;
  await settle(page);
  await page.screenshot({ path: `${shots}/${name}.png` });
}

const quickStart = async (page: Page, seed = "4242") => {
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
};
const inGame = (page: Page) => expect(page.getByTestId("pocket-button")).toBeVisible({ timeout: 60_000 });

test("the first career on a device asks how to get around, once; the answer shows in Settings, which changes it", async ({ page }, info) => {
  test.setTimeout(120_000);
  const phone = info.project.name === "phone";
  if (shots && phone) await page.setViewportSize({ width: 390, height: 844 });
  await askForOffer(page);
  await page.goto("./");
  await quickStart(page);
  const offer = page.getByRole("dialog", { name: "How do you want to get around?" });
  await expect(offer).toBeVisible();
  // Walking (the default) has the focus; nothing has started yet.
  await expect(offer.getByTestId("offer-walk")).toBeFocused();
  await expect(page.getByTestId("setup")).toBeVisible();
  await shoot(page, phone, "first-run-offer");
  await offer.getByTestId("offer-quick").click();
  await expect(offer).toHaveCount(0);
  await inGame(page);
  expect(await stored(page, OFFERED)).toBe("1");
  expect(await stored(page, "mandate.quickMode")).toBe("1");

  // In the game: Settings from the ⋯ menu shows quick mode on.
  const menu = await pocketMenu(page);
  await expect(menu.getByTestId("quick-mode")).toHaveAttribute("aria-pressed", "true");
  await menu.getByTestId("open-settings").click();
  const settings = page.getByRole("dialog", { name: "Settings" });
  await expect(settings).toBeVisible();
  await expect(settings.getByTestId("settings-quick")).toBeChecked();
  await shoot(page, phone, "settings");
  // Back to walking, by the keyboard; Escape closes.
  await settings.getByTestId("settings-walk").focus();
  await page.keyboard.press("Space");
  await expect(settings.getByTestId("settings-walk")).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(settings).toHaveCount(0);
  expect(await stored(page, "mandate.quickMode")).toBe("0");
  // The game is still there, and Escape did not close anything else.
  await expect(page.getByTestId("pocket-button")).toBeVisible();

  // Never asked again: a new career on this device starts at once.
  await page.goto("./");
  await quickStart(page, "4243");
  await inGame(page);
  await expect(page.getByTestId("quick-offer")).toHaveCount(0);
});

test("Settings from the title: keyboard reachable, kept on the device; motion, the battery saver and local knowledge's default take effect", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("./");
  const open = page.getByTestId("open-settings-title");
  await open.click();
  const settings = page.getByRole("dialog", { name: "Settings" });
  await expect(settings).toBeVisible();
  await expect(settings.getByRole("heading", { name: "Settings" })).toBeFocused();
  // The defaults: walking, no battery saver, motion as the device asks, local knowledge off.
  await expect(settings.getByTestId("settings-walk")).toBeChecked();
  await expect(settings.getByTestId("settings-battery")).not.toBeChecked();
  await expect(settings.getByTestId("settings-motion-system")).toBeChecked();
  await expect(settings.getByTestId("settings-local")).not.toBeChecked();
  // Tab stays inside the dialog.
  for (let i = 0; i < 12; i++) {
    await page.keyboard.press("Tab");
    expect(await page.evaluate(() => !!document.activeElement?.closest("[data-testid='settings']"))).toBe(true);
  }
  await settings.getByTestId("settings-motion-reduce").check();
  await expect(page.locator("html")).toHaveAttribute("data-motion", "reduce");
  await settings.getByTestId("settings-battery").check();
  await settings.getByTestId("settings-local").check();
  await settings.getByTestId("settings-done").click();
  await expect(settings).toHaveCount(0);
  await expect(open).toBeFocused();
  // "Start with local knowledge" starts where Settings put it.
  await expect(page.getByTestId("local-knowledge-toggle")).toBeChecked();

  // Kept on this device: a reload keeps them.
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-motion", "reduce");
  await expect(page.getByTestId("local-knowledge-toggle")).toBeChecked();
  // Uncheck for this career only (the knowledge is not under test here).
  await page.getByTestId("local-knowledge-toggle").uncheck();
  await quickStart(page);
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 60_000 });

  // Reduced motion from Settings, with the device asking for none: the pocket appears without sliding.
  await page.getByTestId("pocket-button").click();
  await expect(page.getByTestId("pocket")).toHaveCSS("animation-name", "none");
  // The battery saver reaches the street: fewer frames, an earlier rest, fewer people out.
  const power = () =>
    page.evaluate(() => {
      const v = (window as unknown as { __townStreet?: { view: { power: { ambientFps: number; maxFps: number; idleMs: number; folkShare: number } } } }).__townStreet?.view;
      return v ? { ...v.power } : null;
    });
  expect(await power()).toEqual({ ambientFps: 8, maxFps: 30, idleMs: 8000, folkShare: 0.5 });

  // Turned off in the game, from the menu: the street draws as before, and motion follows the device again.
  const menu = await pocketMenu(page);
  await menu.getByTestId("open-settings").click();
  await settings.getByTestId("settings-battery").uncheck();
  await settings.getByTestId("settings-motion-system").check();
  await expect(page.locator("html")).not.toHaveAttribute("data-motion");
  await settings.getByTestId("settings-close").click();
  await expect(settings).toHaveCount(0);
  expect(await power()).toEqual({ ambientFps: 15, maxFps: 0, idleMs: 20000, folkShare: 1 });
});

test("full motion from Settings overrides a device that asks for reduced motion", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "on a phone the pocket slides up (beside the Notebook on a wide screen it appears in place)");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.addInitScript(() => {
    try {
      localStorage.setItem("mandate.motion", "full");
    } catch {
      // Storage blocked: the device's preference applies.
    }
  });
  await page.goto("./");
  await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
  await quickStart(page);
  await inGame(page);
  await page.getByTestId("pocket-button").click();
  await expect(page.getByTestId("pocket")).toHaveCSS("animation-name", "sheet-up");
});
