import { expect, test } from "@playwright/test";
import { endTurnSettled, startRun } from "./midrun";
import { openFold, openPocket, quickMode, showPlaces } from "./pocket";
import { seedFor } from "./seeds";

// This spec opens places' panels (the Places tab): quick mode (otherwise a place with a room is walked into, M6 note 6).
test.beforeEach(async ({ page }) => quickMode(page));
// An iPhone-size page at device scale 2 on either project; screenshots on the phone project.
test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 });

// Owner decisions of 2026-12-16. Decision 4: when the player's own party
// holds the top job, the filing form offers a challenge through the office's
// candidate selection (DEC-015; the base constitution holds open primaries),
// with the odds the engine rolls the day the campaign opens; filing is the
// challenge. Decision 3: Today lists the player's laws in force with what
// each adds to the record of work a month. Real worlds from tests/seeds.json
// (`primary_for_the_executive_within_30_turns`,
// `own_law_on_the_record_within_24_turns`); nothing here decides an outcome.
// PRIMARY_SHOTS=<dir> saves the phone screenshots there.

const shot = (name: string, out: (n: string) => string) => (process.env.PRIMARY_SHOTS ? `${process.env.PRIMARY_SHOTS}/${name}` : out(name));

test("challenge the party's own mayor in a primary", async ({ page }, info) => {
  test.setTimeout(300_000);
  await startRun(page, seedFor("primary_for_the_executive_within_30_turns"), false);

  await showPlaces(page);
  await page.getByTestId("spot-town_hall").first().click();
  const cal = page.getByTestId("election-calendar");
  await expect(cal).toBeVisible({ timeout: 30_000 });
  const primary = cal.getByTestId("primary");
  await expect(primary).toBeVisible();
  await expect(primary).toContainText("Decided by an open primary of your party's voters the day the campaign opens.");
  await expect(primary.getByTestId("primary-odds")).toHaveText(/^Your chance against .+ today: \d+%$/);
  await expect(primary).toContainText(/Losing costs you \d+ Standing with your party\./);
  await expect(cal.getByTestId("nomination-notes").filter({ has: page.getByTestId("primary") })).toContainText("you face them for your party's nomination");
  await cal.getByText("Challenge for Mayor").click();
  await expect(cal.getByRole("radio", { name: "Challenge for Mayor" })).toBeChecked();
  if (info.project.name === "phone") {
    await primary.scrollIntoViewIfNeeded();
    await page.screenshot({ path: shot("primary-filing.png", (n) => info.outputPath(n)) });
  }

  // The campaign opens: the primary is decided, and the player is in a race
  // (the office's when they won, their seat's when they lost).
  await showPlaces(page);
  await page.getByTestId("spot-party_office").first().click();
  for (let i = 0; i < 30 && (await page.getByTestId("my-race").count()) === 0; i++) await endTurnSettled(page);
  const race = page.getByTestId("my-race");
  await expect(race).toBeVisible();
  const won = (await race.getByRole("heading", { name: "Mayor" }).count()) > 0;
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").first().click();
  await expect(cal).toBeVisible({ timeout: 30_000 });
  // Decided: the odds are no longer shown.
  await expect(cal.getByTestId("primary")).toHaveCount(0);
  if (won) {
    await expect(cal.getByTestId("nomination-refused")).toHaveCount(0);
  } else {
    await expect(cal.getByTestId("nomination-refused")).toContainText(/beat you for your party's nomination for Mayor\. You are running for your seat in Ward \d+\./);
  }
  if (info.project.name === "phone") {
    await (won ? cal : cal.getByTestId("nomination-refused")).scrollIntoViewIfNeeded();
    await page.screenshot({ path: shot(won ? "primary-won.png" : "primary-lost.png", (n) => info.outputPath(n)) });
  }
});

test("Today lists the player's laws on their record of work", async ({ page }, info) => {
  test.setTimeout(300_000);
  await startRun(page, seedFor("own_law_on_the_record_within_24_turns"), false);
  // Only laws enacted in play count: draft the affordable housing programme
  // at its defaults and introduce it, then end turns until it is in force.
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").first().click();
  const panel = page.getByTestId("place-panel");
  const catalog = panel.getByTestId("catalog");
  await catalog.getByRole("button", { name: /Affordable housing/ }).first().click();
  await catalog.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Draft created/);
  await panel.getByTestId("bills").getByRole("button", { name: "Introduce to council" }).click();
  await expect(page.getByTestId("toast")).toHaveText(/Bill introduced/);
  await panel.getByRole("button", { name: "Close" }).first().click();
  await expect(panel).toHaveCount(0);
  const laws = page.getByTestId("record-laws");
  for (let i = 0; i <= 24; i++) {
    const pocket = await openPocket(page, "today");
    await openFold(pocket.getByTestId("pocket-standing"));
    if ((await laws.count()) > 0) break;
    await pocket.getByRole("button", { name: "Close" }).first().click();
    await endTurnSettled(page);
  }
  await expect(laws).toBeVisible();
  // Then what the bill promised beside what it has done (2026-12-17), in the card's own figures.
  await expect(laws.getByTestId("record-law").first()).toHaveText(
    /^Affordable housing.*: \+\d+\.\d a month \((answers a pressing need|answers a real need|answers little need|names no worry), \d+% under way\) Promised (no |[\d,]+ )?homes started within (a year|three years|five years) of passing \((it passed this month|it has been a month|it has been \d+ months)\)(, the first budget not funding it)?; [\d,]+ started so far\.$/,
  );
  await expect(laws).toContainText("Bills, votes and meetings alone lift it to");
  if (info.project.name === "phone") {
    await laws.scrollIntoViewIfNeeded();
    await page.screenshot({ path: shot("record-laws.png", (n) => info.outputPath(n)) });
  }
});
