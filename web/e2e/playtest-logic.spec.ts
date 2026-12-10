import type { Page } from "@playwright/test";
import { expect, test } from "./csp";
import { openPocket, quickMode, showPlaces } from "./pocket";

// The logic a full playtest on a phone read as broken (2026-12-09), on the
// screens that showed it, at 390 px:
//
// - the chamber's count gives the chance the bill passes, and names a
//   member's own view of it and the lobbying they have had (members voted
//   against their party's line, and the count fell between turns, for
//   reasons it never named);
// - a lobbying outcome says how far the member moved and where that leaves
//   them ("came round" while still leaning no);
// - the town card says why the rival is the rival (the rival changed and
//   nothing said why).
//
// `SHOTS=<dir>` saves the views (390 x 844, scale 2) for the progress note;
// `BEFORE=1` only saves them (the build before the fixes has none of this).
const shots = process.env.SHOTS;
const before = !!process.env.BEFORE;
const tag = before ? "before" : "after";
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });
test.beforeEach(async ({ page }) => quickMode(page));

async function shot(page: Page, name: string) {
  if (shots) await page.screenshot({ path: `${shots}/plt-${name}-${tag}.png` });
}

const raw = /⟦|\{\s*\$/;

test("playtest logic: the count's chance and reasons, a lobbying outcome's figures, the rival's reason", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "a phone's width");
  test.setTimeout(180_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill("31337");
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });

  // The rival, and why.
  const card = (await openPocket(page, "town")).getByTestId("town-card");
  await expect(card.getByTestId("town-rival")).toBeVisible();
  await card.getByTestId("town-rival").scrollIntoViewIfNeeded();
  await shot(page, "town-rival");
  if (!before) {
    await expect(card.getByTestId("town-rival-why")).toHaveText(/\S/);
    expect(await card.textContent()).not.toMatch(raw);
  }

  // A bill before the council, and the count in the chamber.
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  const panel = page.getByTestId("place-panel");
  await expect(panel.getByTestId("you-are-here-panel")).toBeVisible();
  const catalog = panel.getByTestId("catalog");
  await catalog.getByRole("button", { name: /Neighbourhood parks|Parks/ }).first().click();
  await catalog.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Draft created/);
  await panel.getByTestId("bills").getByRole("button", { name: "Introduce to council" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Bill introduced/);
  await expect(page.getByTestId("where-place")).toHaveText("Council chamber", { timeout: 30_000 });
  const whip = panel.getByTestId("whip");
  await expect(whip.getByText(/Expected yes/)).toBeVisible();
  const toast = page.getByTestId("toast");
  if ((await toast.count()) > 0) await toast.getByRole("button").first().click();
  await expect(toast).toHaveCount(0);
  await whip.getByText(/Expected yes/).evaluate((el) => el.scrollIntoView({ block: "start" }));
  await shot(page, "whip");
  if (!before) {
    await expect(whip.getByTestId("pass-chance")).toHaveText(/^\d+% chance it passes as things stand/);
    expect(await whip.textContent()).not.toMatch(raw);
  }

  // Lobby the first member the count offers, and read the outcome.
  await whip.getByTestId("whip-talk").first().click();
  const box = page.getByTestId("talk-panel");
  await expect(box.getByTestId("talk-arguments")).toBeVisible();
  await box.getByRole("button", { name: /Make the case/ }).click();
  for (let i = 0; i < 20 && (await box.getByTestId("talk-outcome").count()) === 0; i++) {
    const more = box.getByTestId("talk-continue");
    if ((await more.count()) > 0) await more.locator("button").click();
    else await page.waitForTimeout(300);
  }
  const outcome = box.getByTestId("talk-outcome");
  await expect(outcome).toBeVisible();
  await shot(page, "lobby-outcome");
  if (!before) {
    await expect(outcome).toHaveText(/(moved your way|was not persuaded) on .+: \d+% to \d+% likely to vote yes, (a yes now|leaning yes|undecided|still leaning no|still a no)\./);
    expect(await box.textContent()).not.toMatch(raw);
  }
});
