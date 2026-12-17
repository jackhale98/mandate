import { expect, test } from "./csp";
import type { Page } from "@playwright/test";
import { quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";
import { useWideFont } from "./wide-font";

// A bill's full impact sheet and the town map's bill-impact layer (DEC-111,
// IMPACT_ESTIMATE §6 and §10 task 5; M6 note 11). A draft's card opens the
// sheet: in quick mode the estimate as tables, the three horizons side by
// side; flipped, one horizon at a time as the engine's sentences. "Show on the
// map" opens the town map on the bill's layer: every neighbourhood the player
// has heard of shaded by what people there would feel from it (its size where
// they have canvassed it and have the papers, else which way only; one never
// heard of is striped, not placed), a legend, a reading and a list. No raw
// key reaches the screen and nothing runs past a 390 px phone with a wide face.
//
// IMPACT_SHEET_SHOTS=<dir> also saves the phone screenshots (390 wide, twice
// the pixel density): the sheet, quick mode's tables and the map layer.

// Places' panels are opened from the Places tab: quick mode (otherwise a place with a room is walked into).
test.beforeEach(async ({ page }) => quickMode(page));
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 });

const watchErrors = (page: Page) => {
  const errors: string[] = [];
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  page.on("pageerror", (e) => errors.push(String(e)));
  return errors;
};

/** No raw Fluent key, content id, placeholder or missing-key marker in an element's text or labels. */
const expectWords = async (page: Page, testId: string, what: string) => {
  const root = page.getByTestId(testId);
  const text = await root.innerText();
  const labels = await root.locator("[aria-label], [title]").evaluateAll((els) => els.map((e) => `${e.getAttribute("aria-label") ?? ""} ${e.getAttribute("title") ?? ""}`).join("\n"));
  for (const [where, s] of [
    ["text", text],
    ["labels", labels],
  ] as const) {
    const bad = s.match(/[^\n]*(⟦|\{ ?\$|\bimpact-|\bui-[a-z]|\btown-map-|town_map_layer|policy[.-])[^\n]*/);
    expect(bad?.[0] ?? null, `${what}: raw key in the ${where}`).toBeNull();
  }
};

/** Nothing in an element runs past the viewport or is cut, and the page never scrolls sideways. */
const expectFits = async (page: Page, testId: string, what: string) => {
  const problems = await page.getByTestId(testId).evaluate((root) => {
    const out: string[] = [];
    const vw = document.documentElement.clientWidth;
    if (document.documentElement.scrollWidth > vw + 1) out.push(`the page scrolls sideways: ${document.documentElement.scrollWidth} > ${vw}`);
    if (root.scrollWidth > root.clientWidth + 1) out.push(`it scrolls sideways: ${root.scrollWidth} > ${root.clientWidth}`);
    for (const el of [root, ...root.querySelectorAll<HTMLElement>("*")]) {
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) continue;
      if (r.right > vw + 1 || r.left < -1) out.push(`${el.tagName.toLowerCase()}.${el.className}: ${Math.round(r.left)}–${Math.round(r.right)} of ${vw}`);
    }
    for (const el of root.querySelectorAll<HTMLElement>("p, li, th, td, h2, h3, h4, button")) {
      // A screen reader's heading or caption is clipped to nothing on purpose.
      if (el.closest(".visually-hidden")) continue;
      if (el.scrollWidth > el.clientWidth + 1) out.push(`${el.tagName.toLowerCase()} is cut: ${el.textContent?.slice(0, 40)}`);
    }
    return out;
  });
  expect(problems, what).toEqual([]);
};

/** Begin, and draft the affordable housing bill at the town hall; returns the place panel. */
const draftAtTownHall = async (page: Page) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("fresh_colleague_and_bill_before_council"));
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  const panel = page.getByTestId("place-panel");
  const catalog = panel.getByTestId("catalog");
  await catalog.getByRole("button", { name: /Affordable housing/ }).first().click();
  await catalog.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Draft created/);
  await page.getByTestId("toast").getByRole("button").click();
  return panel;
};

test("a bill's card opens its full sheet: tables in quick mode, sentences by horizon, and the map", async ({ page }) => {
  test.setTimeout(180_000);
  const errors = watchErrors(page);
  await useWideFont(page);
  const panel = await draftAtTownHall(page);
  const card = panel.getByTestId("bills").locator("article.bill").first();
  await card.getByTestId("impact-open").click();
  const sheet = page.getByTestId("impact-sheet");
  await expect(sheet).toBeVisible();
  await expect(sheet.getByRole("heading", { level: 2 })).toHaveText(/Affordable housing/);
  await expect(sheet.getByRole("heading", { level: 2 })).toBeFocused();

  // Quick mode: tables. The outcomes at one, three and five years, side by side; the bill's own count first.
  await expect(sheet).toHaveAttribute("data-mode", "tables");
  const table = sheet.getByTestId("impact-table");
  await expect(table.locator("thead th")).toHaveCount(4);
  await expect(table.locator("thead th").nth(1)).toContainText("After a year");
  await expect(table.locator("thead th").nth(3)).toContainText("After five years");
  const rows = table.getByTestId("impact-row");
  expect(await rows.count()).toBeGreaterThan(3);
  await expect(rows.first().locator("th")).toHaveText("Homes started");
  await expect(rows.first().locator("td")).toHaveCount(3);
  await expect(sheet.getByTestId("impact-money-table")).toContainText("Yearly cost");
  // Where: each neighbourhood under what people there would feel.
  const where = sheet.getByTestId("impact-where-table");
  await expect(where).toBeVisible();
  expect(await where.locator("tbody tr").count()).toBeGreaterThan(0);
  await expectWords(page, "impact-sheet", "the sheet as tables");
  await expectFits(page, "impact-sheet", "the sheet as tables at 390");
  if (process.env.IMPACT_SHEET_SHOTS) {
    await page.waitForTimeout(400);
    await page.screenshot({ path: `${process.env.IMPACT_SHEET_SHOTS}/impact-sheet-quick-390.png` });
  }

  // Flipped: one horizon at a time, the card's first, as the engine's sentences; the keyboard moves between them.
  await sheet.getByTestId("impact-sheet-tables").click();
  await expect(sheet).toHaveAttribute("data-mode", "sentences");
  const tabs = sheet.getByRole("tab");
  await expect(tabs).toHaveCount(3);
  const chosen = sheet.locator("[role=tab][aria-selected=true]");
  await expect(chosen).toHaveCount(1);
  const panelLines = sheet.getByTestId("impact-horizon-panel").locator("li");
  // The first year may be one the budget does not fund: the homes line then says none are started yet
  // (a bill's numbers tell one story, 2026-12-17); sized, it counts them, as it does by five years.
  await expect(panelLines.first()).toHaveText(/(?:\d[\d,]* homes started|No homes are started yet)\.$/);
  await chosen.focus();
  await page.keyboard.press("End");
  await expect(sheet.getByTestId("impact-horizon-panel")).toHaveAttribute("data-months", "60");
  await expect(panelLines.first()).toHaveText(/\d[\d,]* homes started\.$/);
  await expect(sheet.locator("[role=tab][data-months='60']")).toBeFocused();
  await page.keyboard.press("Home");
  await expect(sheet.getByTestId("impact-horizon-panel")).toHaveAttribute("data-months", "12");
  await expect(sheet.getByTestId("impact-sheet-cost")).toHaveText(/^Costs .+ a year, .+% of the budget\./);
  await expect(sheet.getByTestId("impact-sheet-when").locator("li")).toContainText(["Fair estimate.", /The statistician's note, read \w+ \d+\./]);
  await expectWords(page, "impact-sheet", "the sheet as sentences");
  await expectFits(page, "impact-sheet", "the sheet as sentences at 390");
  if (process.env.IMPACT_SHEET_SHOTS) {
    await sheet.locator("[role=tab][aria-selected=true]").click();
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(400);
    await page.screenshot({ path: `${process.env.IMPACT_SHEET_SHOTS}/impact-sheet-390.png` });
  }
  // The narrowest phone too.
  await page.setViewportSize({ width: 320, height: 740 });
  await expectFits(page, "impact-sheet", "the sheet at 320");
  await page.setViewportSize({ width: 390, height: 844 });

  // Show on the map: the town map opens on the bill's layer, this bill chosen.
  const bill = await sheet.getAttribute("data-bill");
  await sheet.getByTestId("impact-show-map").click();
  await expect(sheet).toHaveCount(0);
  await expect(page.getByTestId("town-map-overlay")).toBeVisible();
  await expect(page.getByTestId("town-map")).toHaveAttribute("data-layer", "bill_impact", { timeout: 15_000 });
  await expect(page.getByTestId("town-map-layer-overlay")).toHaveAttribute("data-kind", "shaded");
  const param = page.getByTestId("town-map-param");
  if ((await param.count()) > 0) await expect(param).toHaveValue(bill ?? "");
  const legend = page.getByTestId("town-map-legend");
  await expect(legend).toHaveAccessibleName("Legend: A bill's impact");
  await expect(legend.locator(".tml-bins li:not([data-testid=town-map-legend-unknown])")).toHaveText([/^Gains a lot \(\d+\)$/, /^Gains \(\d+\)$/, /^Little change \(\d+\)$/, /^Loses \(\d+\)$/, /^Loses a lot \(\d+\)$/]);
  // Colour is never alone: the loss arm's swatches are striped.
  await expect(legend.locator(".tml-bins li .tml-loss")).toHaveCount(2);
  // A neighbourhood the player has heard of read out: its feeling in words (its size, or which way only).
  const hoods = page.getByTestId("town-map-hood");
  expect(await hoods.count()).toBeGreaterThan(1);
  const known = page.locator("[data-testid=town-map-hood][data-known=true]");
  expect(await known.count(), "the player has heard of a neighbourhood").toBeGreaterThan(0);
  // Labels give way to larger neighbourhoods' at the opening zoom; zoom in until one the player knows is shown.
  const knownShown = page.locator("[data-testid=town-map-hood][data-known=true][data-shown=\"1\"]");
  for (let i = 0; i < 4 && (await knownShown.count()) === 0; i++) {
    await page.getByRole("button", { name: "Zoom in" }).click();
    await page.waitForTimeout(300);
  }
  await knownShown.first().focus();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("town-map-readout-value")).toHaveText(/^Affordable housing.*: (Gains a lot|Gains|Little change|Loses|Loses a lot|(Gains|Loses) \(how much, not known\))$/);
  // One never heard of is not placed: striped, and said so.
  for (const h of await page.locator("[data-testid=town-map-hood][data-known=false]").all()) await expect(h).toContainText("Not known yet");
  await expectWords(page, "town-map-overlay", "the layer");
  await expectFits(page, "town-map-panel", "the layer's legend at 390");
  if (process.env.IMPACT_SHEET_SHOTS) {
    await page.waitForTimeout(900);
    await page.screenshot({ path: `${process.env.IMPACT_SHEET_SHOTS}/impact-sheet-map-390.png` });
  }
  // The list: every neighbourhood named with its reading (the text alternative).
  await page.getByTestId("town-map-list-toggle").click();
  const list = page.getByTestId("town-map-list");
  await expect(list).toBeVisible();
  await expect(list.getByTestId("town-map-list-hood")).toHaveCount(await hoods.count());
  await expect(list.locator("[data-testid=town-map-list-hood][data-known=true]").first()).toContainText(/Affordable housing.*: (Gains a lot|Gains|Little change|Loses|Loses a lot)/);
  await expectWords(page, "town-map-list", "the layer as a list");
  await expectFits(page, "town-map-list", "the layer as a list at 390");
  if (process.env.IMPACT_SHEET_SHOTS) {
    await page.waitForTimeout(300);
    await page.screenshot({ path: `${process.env.IMPACT_SHEET_SHOTS}/impact-sheet-map-list-390.png` });
  }
  expect(errors).toEqual([]);
});
