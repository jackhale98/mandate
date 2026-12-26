import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./csp";
import { playTo, startRun } from "./midrun";
import { openPocket, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// Vote on impact, tasks 4 and 8 (DEC-111; IMPACT_ESTIMATE §4, §10): the
// estimate where the player chooses. A family proposal's options each carry
// their package's estimate, sized at the level the player has (at the town
// hall, the statistician's note: "Fair estimate", dated); an arc's decision
// option that drafts a bill carries that bill's estimate, as the impact
// lines of a bill's card; options that only move opinions carry none. No raw
// key reaches the screen; on a phone nothing runs past 390 px.
//
// IMPACT_CHOICES_SHOTS=<dir> also saves the phone screenshots (390 wide,
// twice the pixel density): a family option's estimate and an arc option's.

test.beforeEach(async ({ page }) => quickMode(page));

const noRawKeys = async (root: Locator, what: string) => {
  const text = await root.innerText();
  const bad = text.match(/[^\n]*(⟦|\{ ?\$|\bimpact-|\baccount-|\bui-[a-z])[^\n]*/);
  expect(bad?.[0] ?? null, `${what}: raw key`).toBeNull();
};

const fitsPhone = async (page: Page, root: Locator, what: string) => {
  const problems = await root.evaluate((el) => {
    const out: string[] = [];
    const vw = document.documentElement.clientWidth;
    if (document.documentElement.scrollWidth > vw + 1) out.push(`the page scrolls sideways: ${document.documentElement.scrollWidth} > ${vw}`);
    for (const e of el.querySelectorAll<HTMLElement>("[data-testid='impact'] *, [data-testid='option-impact']")) {
      const r = e.getBoundingClientRect();
      if (r.width === 0) continue;
      if (r.right > vw + 1) out.push(`${e.tagName.toLowerCase()} ends at ${Math.round(r.right)} of ${vw}`);
    }
    return out;
  });
  expect(problems, what).toEqual([]);
  void page;
};

test("a family option and an arc option carry the estimate of the bill they make", async ({ page }, info) => {
  test.setTimeout(300_000);
  const shots = info.project.name === "phone" ? process.env.IMPACT_CHOICES_SHOTS : undefined;
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));

  // A family proposal at the desk (tests/seeds.json `proposal_at_the_desk_and_the_mine`): at the town hall, the note.
  await startRun(page, seedFor("proposal_at_the_desk_and_the_mine"));
  await playTo(page, 6);
  const pocket = await showPlaces(page);
  await pocket.getByTestId("spot-town_hall").first().click();
  const hall = page.getByTestId("place-panel");
  await expect(hall).toBeVisible();
  if ((await hall.getByTestId("you-are-here-panel").count()) === 0) await hall.getByRole("button", { name: "Go here" }).click();
  await expect(hall.getByTestId("you-are-here-panel")).toBeVisible();
  await hall.getByTestId("desk-proposals").locator('li[data-level]:not([data-level="heard"])').first().locator("button.rw-go").click();
  const sheet = page.getByTestId("proposal-sheet");
  await expect(sheet.getByTestId("proposal-package")).toBeVisible();
  // Every available option says what it would do; the package's estimate is the statistician's.
  const options = sheet.locator('li.pp-opt[data-available="true"]');
  const n = await options.count();
  expect(n).toBeGreaterThan(0);
  for (let i = 0; i < n; i++) await expect(options.nth(i).getByTestId("option-impact")).not.toBeEmpty();
  const impact = sheet.getByTestId("impact");
  await expect(impact.getByTestId("impact-when")).toContainText("Fair estimate.");
  await expect(impact.getByTestId("impact-when")).toContainText("The statistician's note, read");
  await noRawKeys(sheet, "the proposal sheet");
  if (info.project.name === "phone") await fitsPhone(page, sheet, "the proposal sheet");
  if (shots) {
    await page.setViewportSize({ width: 390, height: 844 });
    await sheet.locator("fieldset.pp-axis").first().evaluate((el) => el.scrollIntoView({ block: "start" }));
    await page.screenshot({ path: `${shots}/impact-4-8-family-option-390.png` });
  }
  await sheet.getByRole("button", { name: "Close" }).first().click();
  await expect(sheet).toHaveCount(0);

  // An arc's decision in a played world (tests/seeds.json `layoffs_decision_on_turn_two`; small, local knowledge: the plant
  // layoffs arc asks on turn 2;
  // crates/mandate-wasm/tests/impact_knowledge.rs plays the same): the option that backs the workers with a bill
  // shows that bill's estimate, and the other options none.
  await startRun(page, seedFor("layoffs_decision_on_turn_two"));
  await playTo(page, 2);
  const needs = (await openPocket(page)).getByTestId("pocket-needs");
  await expect(needs).toBeVisible();
  const choose = needs.getByRole("button", { name: "Choose" }).first();
  await choose.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await choose.click();
  const dsheet = page.getByTestId("decision-sheet");
  await expect(dsheet).toBeVisible();
  await dsheet.evaluate((el) => Promise.all(el.getAnimations().map((a) => a.finished)));
  const opts = dsheet.getByTestId("decision-options").locator("li.option");
  const withImpact = opts.filter({ has: page.getByTestId("impact") });
  await expect(withImpact).toHaveCount(1);
  const est = withImpact.getByTestId("impact");
  await expect(est.getByTestId("impact-lines")).not.toBeEmpty();
  await expect(est.getByTestId("impact-cost")).not.toBeEmpty();
  await expect(est.getByTestId("impact-when")).toContainText(/estimate|No figures yet/);
  await noRawKeys(dsheet, "the decision sheet");
  if (info.project.name === "phone") await fitsPhone(page, dsheet, "the decision sheet");
  if (shots) {
    await page.setViewportSize({ width: 390, height: 844 });
    await withImpact.evaluate((el) => el.scrollIntoView({ block: "start" }));
    await page.screenshot({ path: `${shots}/impact-4-8-arc-option-390.png` });
  }
  expect(errors).toEqual([]);
});
