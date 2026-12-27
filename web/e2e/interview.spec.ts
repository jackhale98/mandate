import { devices, expect, test, type Locator, type Page } from "@playwright/test";
import { startRun } from "./midrun";
import { openAgenda, openPocket, quickMode } from "./pocket";
import { seedFor } from "./seeds";

// Interviews and speeches as exchange scenes (EXCHANGE_SCENES §17;
// BEING_THERE §2). The press is an interview: from the agenda's "Talk to the
// press", the talk offers "Sit down for an interview", and choosing it opens
// the scene: two people across a desk, two rounds, the paper's readers as the
// room, each line with its chance of a slip shown. The town hall meeting is a
// scene on the crowd layout with one question from the floor. On an iPhone's
// 390 × 844 nothing runs off the side and every answer is in reach without
// scrolling the page. Both in quick mode and in the default (walk-first) mode.
//   - SHOTS=<dir> (phone project) writes the review screenshots at 390 px.

const SEED = "4242";
const raw = /⟦|\{\s*\$|\b(exchange|press|ui|verb)-[a-z]+(-[a-z]+)*\b/;

async function noRaw(l: Locator) {
  expect((await l.innerText()).replace(/\s+/g, " ")).not.toMatch(raw);
}

/** At 390 × 844: no sideways page scroll, and every answer button inside the screen. */
async function fits(page: Page, scene: Locator) {
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  const inView = await scene.evaluate((s) =>
    [...s.querySelectorAll<HTMLElement>("[data-testid='scene-option'] [data-choice]")].map((b) => {
      const r = b.getBoundingClientRect();
      return r.left >= 0 && r.right <= window.innerWidth + 1 && r.top >= 0 && r.bottom <= window.innerHeight + 1 && r.height >= 40;
    }),
  );
  expect(inView.length).toBeGreaterThan(0);
  expect(inView.every(Boolean), JSON.stringify(inView)).toBe(true);
}

/** The answers read differently (§17.3): no two labels alike, at most one "What you heard in …", no
 *  neighborhood named by two answers, and at least three kinds of answer. */
async function distinct(scene: Locator) {
  const rows = scene.getByTestId("scene-option");
  const labels = (await rows.locator(".scn-opt-label").allInnerTexts()).map((t) => t.replace(/^\d+\.?\s*/, "").replace(/\s+/g, " ").trim());
  expect(new Set(labels).size, JSON.stringify(labels)).toBe(labels.length);
  expect(labels.filter((l) => l.startsWith("What you heard")).length, JSON.stringify(labels)).toBeLessThanOrEqual(1);
  const kinds = await rows.evaluateAll((els) => els.map((e) => e.getAttribute("data-kind")));
  expect(new Set(kinds).size, JSON.stringify(kinds)).toBeGreaterThanOrEqual(3);
}

async function shot(page: Page, name: string) {
  const dir = process.env.SHOTS;
  if (!dir) return;
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: `${dir}/${name}-390.png` });
}

/** Play a scene to its result, the first line each round; staged, with Continue between rounds. */
async function playThrough(page: Page, scene: Locator, rounds: number, shotName: string | null) {
  for (let round = 1; round <= rounds; round++) {
    await expect(scene).toHaveAttribute("data-round", String(round), { timeout: 15_000 });
    await expect(scene.getByTestId("scene-option").first()).toBeVisible();
    await noRaw(scene);
    await fits(page, scene);
    await distinct(scene);
    if (round === 1 && shotName) await shot(page, shotName);
    await scene.getByTestId("scene-option").first().locator("[data-choice]").click();
    if ((await scene.getAttribute("data-mode")) === "stage") {
      await expect(scene.getByTestId("scene-continue")).toBeVisible({ timeout: 15_000 });
      await scene.getByTestId("scene-continue").click();
    }
  }
  const result = scene.getByTestId("scene-result");
  await expect(result).toBeVisible({ timeout: 15_000 });
  expect(["won", "split", "lost"]).toContain(await result.getAttribute("data-outcome"));
  await expect(scene.getByTestId("scene-paper")).not.toBeEmpty();
  await noRaw(scene);
  return result;
}

async function interview(page: Page) {
  const agenda = await openAgenda(page);
  await agenda.getByText("Talk to the press", { exact: true }).first().click();
  const open = agenda.getByTestId("verb-talk-open");
  await open.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await open.click();
  const box = page.getByTestId("talk-panel");
  await expect(box).toBeVisible({ timeout: 30_000 });
  const choice = box.getByTestId("talk-topic-choice.press.interview");
  await expect(choice).toBeVisible();
  await expect(choice.getByTestId("talk-costs")).toContainText("two rounds");
  await expect(box.getByTestId("talk-topic-choice.press.general")).toHaveCount(0);
  await noRaw(box);
  await choice.getByRole("button").click();
  const scene = page.getByTestId("scene");
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
  await expect(box).toHaveCount(0);
  return scene;
}

test.describe("quick mode", () => {
  test.beforeEach(async ({ page }) => quickMode(page));

  test("the press is an interview across a desk: two rounds, the slip on each line, the paper's account", async ({ page }) => {
    test.setTimeout(240_000);
    await page.setViewportSize({ width: 390, height: 844 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    // With local knowledge (the town's people and worries): what the player heard is a line too.
    await startRun(page, SEED, true);
    const scene = await interview(page);
    await expect(scene).toHaveAttribute("data-layout", "interview");
    if ((await scene.getAttribute("data-mode")) === "plain") await scene.getByTestId("scene-plain-toggle").click();
    await expect(scene).toHaveAttribute("data-mode", "stage");
    await expect(scene.getByTestId("scene-desk")).toBeVisible();
    // Every line but the safe one carries its chance: the slip, shown as the line's odds and as its cost.
    const lines = scene.locator("[data-testid='scene-option']:not([data-safe='true'])");
    expect(await lines.count()).toBeGreaterThan(0);
    for (const l of await lines.all()) {
      await expect(l.locator(".scn-tag-chance")).toHaveText(/\d+%/);
      await expect(l).toContainText("slip");
    }
    await playThrough(page, scene, 2, "interview-round");
    await shot(page, "interview-result");
    await scene.getByTestId("scene-close").click();
    await expect(scene).toHaveCount(0);
  });

  test("the town hall meeting is a scene: the floor asks one question in a full room", async ({ page }) => {
    test.setTimeout(240_000);
    await page.setViewportSize({ width: 390, height: 844 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await startRun(page, SEED, false);
    const agenda = await openAgenda(page);
    await agenda.getByText("Hold a town hall", { exact: true }).first().click();
    const form = agenda.getByTestId("form-town_hall");
    await form.getByTestId("action-do").click();
    const scene = page.getByTestId("scene");
    await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 30_000 });
    await expect(scene).toHaveAttribute("data-layout", "crowd");
    if ((await scene.getAttribute("data-mode")) === "plain") await scene.getByTestId("scene-plain-toggle").click();
    await expect(page.getByTestId("toast")).toHaveCount(0);
    await playThrough(page, scene, 1, "townhall-question");
  });
});

test("the default mode: the town hall walks there first, and the meeting opens there", async ({ page }) => {
  test.setTimeout(240_000);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await startRun(page, SEED, false);
  const agenda = await openAgenda(page);
  await agenda.getByText("Hold a town hall", { exact: true }).first().click();
  const form = agenda.getByTestId("form-town_hall");
  const go = form.getByTestId("action-go-to");
  // Away from where it is done: "Go to …", and nothing is done from the list.
  if ((await go.count()) > 0) {
    await go.click();
    await expect(page.getByTestId("pocket")).toHaveCount(0, { timeout: 30_000 });
    // Arrived: the place's own form does it there.
    const here = page.locator("[data-testid='place-action-town_hall'], [data-testid='hotspot-action-town_hall']").first();
    if ((await here.count()) === 0) {
      const again = await openPocket(page, "today");
      await openAgenda(page);
      await again.getByText("Hold a town hall", { exact: true }).first().click();
      await again.getByTestId("form-town_hall").getByTestId("action-do").click();
    } else await here.getByTestId("action-do").click();
  } else await form.getByTestId("action-do").click();
  const scene = page.getByTestId("scene");
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 30_000 });
  await expect(scene).toHaveAttribute("data-layout", "crowd");
  await shot(page, "town-hall-walked-to");
  await fits(page, scene);
});

// The record speaks (EXCHANGE_SCENES §17): the rival's debate on the turn the pinned world opens it
// (e2e/exchange.spec.ts), with the player's votes cast on the way there the way their ward leans, so a vote
// the room leans with can be an answer. Screenshots only (SHOTS=<dir>, phone project).
test("screenshots: a debate round where the record speaks", async ({ page }, info) => {
  test.skip(!process.env.SHOTS || info.project.name !== "phone", "screenshots only with SHOTS=<dir>, on the phone project");
  test.setTimeout(900_000);
  await quickMode(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await startRun(page, seedFor("campaign_debate_on_turn_22"), false);
  let voted = 0;
  for (;;) {
    const sub = (await page.locator(".gamebar-sub").first().textContent()) ?? "";
    const turn = Number(/Turn (\d+)/.exec(sub)?.[1] ?? "0");
    if (turn >= 22) break;
    // Every vote waiting: the way the ward leans.
    for (let k = 0; k < 4; k++) {
      const pocket = await openPocket(page, "today");
      const row = pocket.locator("[data-need='vote']").first();
      if ((await row.count()) === 0) break;
      // The row goes as its vote is recorded: nothing to open then.
      if (!(await row.locator(".rw-main").click({ timeout: 5_000 }).then(() => true, () => false))) break;
      const ward = page.getByTestId("ward-view").first();
      await ward.waitFor({ timeout: 5_000 }).catch(() => undefined);
      if ((await ward.count()) === 0) break;
      const [yes, no] = [...((await ward.textContent()) ?? "").matchAll(/(\d+)%/g)].map((m) => Number(m[1]));
      const vote = page.getByRole("button", { name: (yes ?? 0) >= (no ?? 0) ? "Vote yes" : "Vote no" }).first();
      if ((await vote.count()) === 0 || !(await vote.isEnabled())) {
        await page.keyboard.press("Escape");
        break;
      }
      const cast = await vote.click({ timeout: 10_000 }).then(() => true, () => false);
      await page.keyboard.press("Escape");
      if (!cast) break;
      voted += 1;
    }
    if ((await page.getByTestId("pocket").count()) > 0) await page.getByTestId("pocket").getByRole("button", { name: "Close" }).first().click();
    await page.getByRole("button", { name: "End turn" }).click();
    await expect(page.locator(".gamebar-sub").first()).toContainText(`Turn ${turn + 1}`, { timeout: 30_000 });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  }
  const pocket = await openPocket(page, "today");
  await pocket.locator("[data-need='scene']").first().locator(".rw-main").click();
  const scene = page.getByTestId("scene");
  await expect(scene).toBeVisible();
  if ((await scene.getAttribute("data-mode")) === "plain") await scene.getByTestId("scene-plain-toggle").click();
  await scene.getByTestId("scene-begin").click();
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
  let spoke = false;
  for (let round = 1; round <= 3; round++) {
    await expect(scene).toHaveAttribute("data-round", String(round), { timeout: 15_000 });
    const record = scene.locator("[data-testid='scene-option'][data-kind='record']").first();
    if (!spoke && (await record.count()) > 0) {
      await shot(page, "debate-record-round");
      spoke = true;
      await record.locator("[data-choice]").click();
    } else await scene.getByTestId("scene-option").first().locator("[data-choice]").click();
    await expect(scene.getByTestId("scene-continue")).toBeVisible({ timeout: 15_000 });
    await scene.getByTestId("scene-continue").click();
  }
  await expect(scene.getByTestId("scene-result")).toBeVisible();
  await shot(page, "debate-result");
  console.log(`votes cast: ${voted}; a record line was offered: ${spoke}`);
});

// The interview's answers on an iPhone (§17.3): both rounds' lists, after the player has heard the town out
// (local knowledge), where the playtest saw one doorstep after another. Screenshots only (SHOTS=<dir>).
test.describe("iPhone", () => {
  const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
  test.use(iphone);

  test("screenshots: an interview's answers read differently", async ({ page }, info) => {
    test.skip(!process.env.SHOTS || info.project.name !== "phone", "screenshots only with SHOTS=<dir>, on the phone project");
    test.setTimeout(240_000);
    await quickMode(page);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await startRun(page, SEED, true);
    const scene = await interview(page);
    if ((await scene.getAttribute("data-mode")) === "plain") await scene.getByTestId("scene-plain-toggle").click();
    for (let round = 1; round <= 2; round++) {
      await expect(scene).toHaveAttribute("data-round", String(round), { timeout: 15_000 });
      await distinct(scene);
      await shot(page, `interview-variety-round${round}`);
      const line = scene.locator("[data-testid='scene-option']:not([data-safe='true'])").first();
      await line.locator("[data-choice]").click();
      await expect(scene.getByTestId("scene-continue")).toBeVisible({ timeout: 15_000 });
      await scene.getByTestId("scene-continue").click();
    }
    await expect(scene.getByTestId("scene-result")).toBeVisible();
  });
});
