import { expect, test } from "@playwright/test";
import { endTurnSettled, startRun } from "./midrun";
import { openFold, openPocket, openRow } from "./pocket";

// M6 note 16: a politician out of office who held a post. Starting with
// local knowledge the player knows the people in office; after the first
// election, one who lost their seat is out of office, and their sheet says
// "Former <post word>, N years" (the engine sends it from "known"), and
// where they work. Phone and desktop; the phone takes a screenshot.
test("a former officeholder's sheet says the post they held", async ({ page }, info) => {
  test.setTimeout(300_000);
  await startRun(page, "4040");
  const night = page.getByTestId("election-night");
  const epilogue = page.getByTestId("open-epilogue");
  for (let i = 0; i < 60 && (await night.count()) === 0 && (await epilogue.count()) === 0; i++) await endTurnSettled(page);
  await expect(night).toBeVisible();
  await night.getByRole("button", { name: "Continue" }).last().click();
  await expect(night).toHaveCount(0);

  // Those out of office now: the "Gone" fold of the People tab.
  const pocket = await openPocket(page, "people");
  const gone = pocket.getByTestId("notebook-people-gone");
  await expect(gone).toBeVisible();
  await openFold(gone);
  const sheet = page.getByTestId("character-sheet");
  const rows = await gone.getByTestId("notebook-person").all();
  let found = false;
  for (const row of rows) {
    await openRow(row);
    await row.getByTestId("notebook-person-name").click();
    await expect(sheet).toBeVisible();
    if ((await sheet.getByTestId("character-former").count()) > 0) {
      found = true;
      break;
    }
    await sheet.getByRole("button", { name: "Close" }).first().click();
    await expect(sheet).toHaveCount(0);
  }
  expect(found, "someone who lost their seat, known from the start").toBe(true);
  await expect(sheet.getByTestId("character-former")).toHaveText(/^Former [A-Z][a-z ]+, (under a year|one year|\d+ years)\.$/);
  await expect(sheet.getByTestId("character-trade-at")).toHaveText(/^(Works at |Laid off when ).+\.$/);
  await expect(sheet).not.toContainText("⟦");
  if (info.project.name === "phone") {
    await page.screenshot({ path: process.env.FORMER_SHOTS ? `${process.env.FORMER_SHOTS}/former-officeholder-sheet.png` : info.outputPath("former-officeholder-sheet.png") });
  }
});
