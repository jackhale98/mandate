import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { endTurnSettled } from "./midrun";
import { openPocket } from "./pocket";
import { seedFor } from "./seeds";

// The challenger's start (DEC-101, amended 2026-12-09): a run may begin with
// the player holding no seat and running for one at the next election. The
// engine finds the race worth running in every world; it is offered sometimes
// as one of the three front pages (then its foot says "Running for:"), and
// when it is not, it is always there to choose outright, under the papers.
// Chosen, turn 1 is in the campaign: the rival's story on Today with something
// to do, the town hall's race with the player on it; ending turns reaches
// election night with the player's own result. Phone screenshots go to
// CHALLENGER_SHOTS when it is set (the progress note's pictures).

interface Opening {
  town: number;
  town_name: string;
  stands: boolean;
}
const here = path.dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(path.resolve(here, "../src/components/fixtures/draft/draft_3.json"), "utf8")) as { openings: Opening[]; challenger: Opening | null };

function shot(info: { outputPath: (name: string) => string }, name: string) {
  return process.env.CHALLENGER_SHOTS ? `${process.env.CHALLENGER_SHOTS}/${name}` : info.outputPath(name);
}

async function draftWorld(page: Page, seed: string) {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  const fold = page.getByTestId("setup");
  if (!(await fold.evaluate((d) => (d as HTMLDetailsElement).open))) await fold.locator("summary").click();
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin a career" }).click();
  const papers = page.getByRole("list", { name: "Front pages" }).getByTestId("draft-opening");
  await expect(papers).toHaveCount(3, { timeout: 180_000 });
  return papers;
}

test("no paper is the race: it is chosen outright under them, turn 1 is the campaign, and election night has the player's result", async ({ page }, info) => {
  test.setTimeout(420_000);
  const phone = info.project.name === "phone";
  if (phone) await page.setViewportSize({ width: 390, height: 844 });
  const c = fixture.challenger;
  if (!c) throw new Error("the fixture's world has no race to stand in");
  expect(fixture.openings.some((o) => o.stands)).toBe(false);
  const papers = await draftWorld(page, "3");
  for (const s of await papers.evaluateAll((els) => els.map((e) => (e as HTMLElement).dataset.stands))) expect(s).toBe("0");

  // Under the papers: the race's headline, where and when, and one button.
  const box = page.getByTestId("draft-challenger");
  await expect(box).toBeVisible();
  await expect(box).toContainText("Or begin with no seat");
  await expect(box.getByTestId("draft-challenger-pitch")).toContainText(c.town_name);
  await expect(box).not.toContainText("⟦");
  const run = box.getByRole("button", { name: `Run in ${c.town_name}` });
  const b = (await run.boundingBox()) ?? { height: 0, width: 0 };
  expect(b.height).toBeGreaterThanOrEqual(44);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
  if (phone) {
    await box.scrollIntoViewIfNeeded();
    await page.screenshot({ path: shot(info, "challenger-outright.png") });
  }
  await run.click();

  // Turn 1: no seat yet, the campaign open, the rival's story on Today with something to do.
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  const pocket = await openPocket(page, "today");
  const row = pocket.locator("[data-testid^='arc-row-']").filter({ hasText: c.town_name }).filter({ hasText: /to do/i });
  await expect(row.first()).toBeVisible();
  await expect(pocket).not.toContainText("⟦");
  if (phone) await page.screenshot({ path: shot(info, "challenger-turn1.png") });
  await pocket.getByRole("button", { name: "Close" }).first().click();

  // To election night: the player was on the ballot, and the night says how it went.
  const night = page.getByTestId("election-night");
  const epilogue = page.getByTestId("open-epilogue");
  for (let i = 0; i < 16 && (await night.count()) === 0 && (await epilogue.count()) === 0; i++) await endTurnSettled(page);
  await expect(night).toBeVisible();
  await expect(night.getByTestId("night-not-running")).toHaveCount(0);
  await expect(night).not.toContainText("⟦");
  if (phone) await page.screenshot({ path: shot(info, "challenger-night.png") });
  await night.getByRole("button", { name: "Continue" }).last().click();
  await expect(night).toHaveCount(0);
});

test("a world whose draft offers the race prints it as a paper that says what the player runs for, and nothing under the papers", async ({ page }, info) => {
  test.setTimeout(240_000);
  const phone = info.project.name === "phone";
  if (phone) await page.setViewportSize({ width: 390, height: 844 });
  const papers = await draftWorld(page, seedFor("draft_offers_the_challenger"));
  const stands = await papers.evaluateAll((els) => els.map((e) => (e as HTMLElement).dataset.stands));
  const i = stands.indexOf("1");
  expect(i).toBeGreaterThanOrEqual(0);
  expect(stands.filter((s) => s === "1")).toHaveLength(1);
  const paper = papers.nth(i);
  await expect(paper.getByTestId("draft-seat")).toContainText("Running for:");
  await expect(paper.getByTestId("draft-pitch")).toContainText("Election in");
  await expect(paper).not.toContainText("⟦");
  await expect(page.getByTestId("draft-challenger")).toHaveCount(0);
  if (phone) {
    // On the phone the papers are a carousel: turn to the race's.
    if (i > 0) await page.getByTestId("paper-dots").getByRole("button").nth(i).click();
    await expect.poll(async () => Math.round((await paper.boundingBox())?.x ?? -1)).toBeLessThan(40);
    await expect(paper.getByTestId("paper-photo")).toHaveAttribute("data-drawn", "1", { timeout: 60_000 });
    await page.screenshot({ path: shot(info, "challenger-paper.png") });
  }
});
