import { expect, test, type Locator, type Page } from "@playwright/test";
import { openPocket, quickMode } from "./pocket";

// What the player believes (FA4: FALLIBLE_ANSWERS §4, §10; POWER_SHAPES §4).
// The Town card says how power is held in town and by whom as the player
// believes it, with a confidence word ("One person says", "People agree",
// "You have seen it"), and, folded, every claim heard with who said it, their
// role, how well placed they are to know, and when (a start with local
// knowledge holds one claim, from local knowledge; claims heard in talk are
// covered against the engine's views in src/components/notebook/Beliefs.test.tsx
// and crates/mandate-wasm/tests/beliefs.rs). Nothing is a number; no raw key
// shows. On the phone project the screenshots for the progress note are
// written at 390 px when SHOTS=<dir>.

const SEED = "4242";
const raw = /⟦|\{\s*\$|\b(claim|closeness|confidence|refuted|shape|ui)-[a-z_]+(-[a-z_]+)*\b/;
const CONFIDENCE = /One person says|People agree|You have seen it/;

const start = async (page: Page, local: boolean) => {
  await page.goto("./");
  if (local) await page.getByTestId("local-knowledge-toggle").check();
  await page.getByPlaceholder("e.g. 20260").fill(SEED);
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
};

async function noRaw(l: Locator) {
  const text = (await l.innerText()).replace(/\s+/g, " ");
  expect(text).not.toMatch(raw);
  expect(text).not.toMatch(/\d+ ?%/);
}

async function shot(page: Page, name: string) {
  const dir = process.env.SHOTS;
  if (!dir) return;
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: `${dir}/${name}.png` });
}

/** The Town card's line on who runs things, with its claims opened. */
async function powerLine(page: Page) {
  const pocket = await openPocket(page, "town");
  const power = pocket.getByTestId("town-power");
  await expect(power).toBeVisible();
  const fold = power.getByTestId("town-power-claims");
  const head = fold.getByTestId("fold-head-town-power-claims");
  if ((await head.getAttribute("aria-expanded")) !== "true") await head.click();
  await expect(power.getByTestId("town-power-belief")).toBeVisible();
  return power;
}

test.beforeEach(async ({ page }, info) => {
  await quickMode(page);
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  // The owner's iPhone width.
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
});

test("with local knowledge: the believed shape and its holder, with a confidence word and where it came from", async ({ page }) => {
  await start(page, true);
  const power = await powerLine(page);
  await expect(power).toHaveAttribute("data-shape", /^shape\./);
  await expect(power.getByTestId("town-power-shape")).not.toBeEmpty();
  await expect(power.getByTestId("belief-confidence").first()).toHaveText(CONFIDENCE);
  await expect(power.getByTestId("town-power-holders")).not.toBeEmpty();
  // A local's knowledge: one claim, believed, from local knowledge.
  const claims = power.getByTestId("belief-claim");
  await expect(claims).toHaveCount(1);
  await expect(claims.first()).toHaveAttribute("data-believed", "true");
  await expect(claims.first().getByTestId("belief-source")).toHaveText(/^Local knowledge · /);
  await noRaw(power);
});

test("the notebook's entry on who runs things carries the belief's word; nothing is a number", async ({ page }, info) => {
  await start(page, true);
  const power = await powerLine(page);
  const believed = power.getByTestId("belief-claim").first();
  const word = ((await believed.getByTestId("belief-confidence").textContent()) ?? "").trim();
  expect(word).toMatch(CONFIDENCE);
  if (info.project.name === "phone") {
    await power.scrollIntoViewIfNeeded();
    await shot(page, "fa4-shape");
  }
  const pocket = await openPocket(page, "town");
  await pocket.getByTestId("notebook-search-open").click();
  await pocket.getByTestId("notebook-search").fill("really runs");
  const results = pocket.getByTestId("notebook-results");
  await expect(results).toContainText("Who really runs");
  await expect(results).toContainText(word);
  await noRaw(results);
  if (info.project.name === "phone") await shot(page, "fa4-notebook");
});
