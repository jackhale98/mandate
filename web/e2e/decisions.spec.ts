import { expect, test } from "@playwright/test";
import { endTurnSettled } from "./midrun";
import { openPocket, pocketMenu } from "./pocket";
import { seedFor } from "./seeds";

// M5c: the director spotlights a dilemma (DEC-077 §4). It is listed in the
// pocket with a badge, opened from there, answered (each option shows its
// trade-offs), and its aftermath explains what happened (DEC-073, DEC-079).

test("a dilemma is opened from the pocket, answered, and explained", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("decision_waits_early"));
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  // Play until the director spotlights a decision (a few turns): the bar's count rises and "Needs you" lists it.
  // The pocket asks for its rows when it opens: wait for them before counting
  // (counting an empty list ended one turn too many, and a decision due in
  // that turn was settled by its default, 2026-11-25).
  const decisionWaits = async () => {
    if ((await page.getByTestId("needs-badge").count()) === 0) return false;
    const pocket = await openPocket(page);
    await expect(pocket.locator("[data-need]").first()).toBeVisible();
    return (await pocket.locator("[data-need='decision']").count()) > 0;
  };
  for (let turn = 1; turn <= 10; turn++) {
    if (await decisionWaits()) break;
    if ((await page.getByTestId("pocket").count()) > 0) {
      await page.keyboard.press("Escape");
      // The pocket slides away on a timer, which a loaded machine has been seen to hold up for over 4 s.
      await expect(page.getByTestId("pocket")).toHaveCount(0, { timeout: 30_000 });
    }
    // The pocket and desk refresh before the button is free again; the night passes before the next look.
    await endTurnSettled(page);
    await expect(
      page.getByText(`Turn ${turn}`, { exact: false }).first(),
    ).toBeVisible();
  }
  await expect(page.getByTestId("needs-badge")).toBeVisible();
  const pocket = await openPocket(page);
  // Under "Needs you" (DEC-113): the decision is a row; Choose opens its sheet.
  const list = pocket.getByTestId("pocket-needs");
  await expect(list).toBeVisible();
  const open = list.getByRole("button", { name: "Choose" }).first();
  await open.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await open.click();
  const sheet = page.getByTestId("decision-sheet");
  await expect(sheet).toBeVisible();
  // Let the sheet finish sliding in before scrolling inside it (slow CI runners).
  await sheet.evaluate((el) =>
    Promise.all(el.getAnimations().map((a) => a.finished)),
  );
  await expect(sheet.getByTestId("decision-situation")).not.toBeEmpty();
  await expect(sheet.getByTestId("decision-deadline")).toContainText(
    /Decide (by|this turn)/,
  );
  // Every option states what it costs before the player commits.
  const options = sheet.getByTestId("decision-options");
  await expect(options.getByText("Costs").first()).toBeVisible();
  await expect(options.getByText("If you don't answer")).toBeVisible();
  await expect(sheet).not.toContainText("⟦");
  const choose = options.locator("button:enabled").first();
  // Clear of the bottom bar on phones.
  await choose.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await expect(choose).toBeInViewport();
  await choose.click();
  const after = sheet.getByTestId("decision-aftermath");
  await expect(after).toBeVisible();
  await expect(after).toContainText("What happened");
  await expect(after.locator("li").first()).toBeVisible();
  await expect(sheet).not.toContainText("⟦");
  // The story so far records it.
  await sheet.getByRole("button", { name: "Close" }).click();
  await expect(sheet).toHaveCount(0);
  await (await pocketMenu(page)).getByTestId("open-story").click();
  await expect(page.getByTestId("story-sheet")).toContainText("You decided on");
});
