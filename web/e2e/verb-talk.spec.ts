import { expect, test } from "./csp";
import { openAgenda, quickMode } from "./pocket";

// Fundraising, the press, the bribe and the leak are conversations (DEC-114,
// B5). From the agenda, the press names whom it is had with and where;
// "Talk to them" goes there and opens the talk panel at the interview, with
// its costs before it is chosen; the interview is a scene (EXCHANGE_SCENES
// §17, e2e/interview.spec.ts plays it). No toast, and no raw keys anywhere.

const raw = /⟦|\{\s*\$|\b(press|verb|why|fundraise|talk|ui)-[a-z]+(-[a-z]+)*\b/;

// Quick mode (DEC-088, amended 2026-12-09): this spec drives the lists' own actions (acting, talking and going
// from a list), which are quick mode's; the default mode's walk-first contract is e2e/walk-first.spec.ts.
test.beforeEach(async ({ page }) => quickMode(page));

test("the press is an interview: whom with, the costs shown, the scene opens", async ({ page }, info) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill("4242");
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });

  const agenda = await openAgenda(page);
  await agenda.getByText("Talk to the press", { exact: true }).first().click();
  const card = agenda.getByTestId("verb-talk-press");
  await expect(card.getByTestId("verb-talk-with")).toBeVisible();
  expect(await card.textContent()).not.toMatch(raw);
  const open = card.getByTestId("verb-talk-open");
  await open.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await open.click();

  const box = page.getByTestId("talk-panel");
  await expect(box).toBeVisible();
  // The interview is a scene (EXCHANGE_SCENES §17): its odds are on each line it offers, so the choice shows its costs.
  const interview = box.getByTestId("talk-topic-choice.press.interview");
  await expect(interview.getByTestId("talk-costs")).toContainText("two rounds");
  expect(await box.textContent()).not.toMatch(raw);
  if (info.project.name === "phone" && process.env.B5_SHOT) {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.screenshot({ path: process.env.B5_SHOT });
  }

  await interview.getByRole("button").click();
  const scene = page.getByTestId("scene");
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
  await expect(scene).toHaveAttribute("data-layout", "interview");
  await expect(page.getByTestId("toast")).toHaveCount(0);
  await expect(box).toHaveCount(0);
});
