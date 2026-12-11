import { devices, expect, test, type Browser, type Locator, type Page, type TestInfo } from "@playwright/test";
import { startRun } from "./midrun";
import { openAgenda, openPocket, quickMode } from "./pocket";
import { seedFor } from "./seeds";

// The negotiation table and the hearing (EXCHANGE_SCENES §6.2, §6.3, §10.3,
// §18), where they start in play, on a phone (iPhone, 390 × 844):
//   - a favour called in puts the creditor across a table: "<name> wants:"
//     and "On the table:" are on screen; offering puts a thing on the table;
//   - the plant's second turn, after its hall meeting, is a table at the
//     works with its owner;
//   - an envelope taken comes out as a story, and the body's members
//     question the player: their faces, and the count the player needs.
// Each world is a cached seed (tests/seeds.json: `favour_table_opens_idle`,
// `works_table_opens_idle`, `hearing_after_an_envelope`): turns are ended
// until the first scene on Today's "Needs you" opens. Each scene is played in
// the plain list (`scene-plain-toggle`) to its result.
//   - SHOTS=<dir> writes `negotiation-*-390.png` and `hearing-*-390.png`.

const raw = /⟦|\{\s*\$|\b(exchange|ui|arc|talk)-[a-z]+(-[a-z]+)*\b/;

async function noRaw(l: Locator) {
  expect((await l.innerText()).replace(/\s+/g, " ")).not.toMatch(raw);
}

async function shot(page: Page, name: string) {
  const dir = process.env.SHOTS;
  if (!dir) return;
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: `${dir}/${name}-390.png` });
}

/** An iPhone's page (390 × 844, touch), in quick mode. */
async function phone(browser: Browser, info: TestInfo): Promise<Page> {
  const ctx = await browser.newContext({
    viewport: { width: 390, height: 844 },
    deviceScaleFactor: 2,
    isMobile: true,
    hasTouch: true,
    userAgent: devices["iPhone 13"].userAgent,
    baseURL: info.project.use.baseURL,
  });
  const page = await ctx.newPage();
  await quickMode(page);
  await page.emulateMedia({ reducedMotion: "reduce" });
  return page;
}

/** End turns (at most `turns`) until Today has a scene row of `layout`; open it. Others are put off ("Later"). */
async function toScene(page: Page, layout: string, turns: number): Promise<Locator> {
  const scene = page.getByTestId("scene");
  for (let i = 0; i <= turns; i++) {
    const pocket = await openPocket(page, "today");
    const rows = pocket.locator("[data-need='scene']");
    if ((await rows.count()) > 0) {
      await rows.first().locator(".rw-main").click();
      await expect(scene).toBeVisible();
      if ((await scene.getAttribute("data-layout")) === layout) return scene;
      await scene.getByTestId("scene-x").click();
      await expect(scene).toHaveCount(0);
    }
    if ((await page.getByTestId("pocket").count()) > 0) await page.getByTestId("pocket").getByRole("button", { name: "Close" }).first().click();
    const sub = (await page.locator(".gamebar-sub").first().textContent()) ?? "";
    const turn = Number(/Turn (\d+)/.exec(sub)?.[1] ?? "0");
    await page.getByRole("button", { name: "End turn" }).click();
    await expect(page.locator(".gamebar-sub").first()).toContainText(`Turn ${turn + 1}`, { timeout: 30_000 });
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  }
  throw new Error(`no ${layout} scene within ${turns} turns`);
}

/** Turn up, in the plain list. */
async function begin(scene: Locator) {
  await expect(scene).toHaveAttribute("data-phase", "open");
  if ((await scene.getAttribute("data-mode")) !== "plain") await scene.getByTestId("scene-plain-toggle").click();
  await expect(scene).toHaveAttribute("data-mode", "plain");
  await scene.getByTestId("scene-begin").click();
  await expect(scene).toHaveAttribute("data-phase", "under_way", { timeout: 15_000 });
}

/** The first line on offer each round (an offer where there is one: `prefer`) until the result. */
async function playOut(page: Page, scene: Locator, prefer: RegExp | null) {
  const result = scene.getByTestId("scene-result");
  for (let i = 0; i < 6 && (await result.count()) === 0; i++) {
    const lines = scene.locator("[data-testid='scene-option'] [data-choice]:not([aria-disabled='true'])");
    await expect(lines.first()).toBeVisible({ timeout: 15_000 });
    await noRaw(scene);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    const offered = prefer ? lines.filter({ hasText: prefer }) : lines;
    const round = await scene.getAttribute("data-round");
    await ((await offered.count()) > 0 ? offered : lines).first().click();
    await expect.poll(async () => (await result.count()) > 0 || (await scene.getAttribute("data-round")) !== round, { timeout: 15_000 }).toBe(true);
  }
  await expect(result).toBeVisible({ timeout: 15_000 });
  expect(["won", "split", "lost"]).toContain(await result.getAttribute("data-outcome"));
  await noRaw(scene);
  return result;
}

test("a favour called in is a table: what they want, what is on the table, a deal or none", async ({ browser }, info) => {
  test.setTimeout(300_000);
  const page = await phone(browser, info);
  await startRun(page, seedFor("favour_table_opens_idle"), false);
  const scene = await toScene(page, "table", 14);
  await noRaw(scene);
  await begin(scene);
  const table = scene.getByTestId("scene-table");
  await expect(table).toBeVisible();
  await expect(scene.getByTestId("scene-table-theirs")).toContainText("wants:");
  await expect(scene.getByTestId("scene-table-yours")).toContainText("nothing yet");
  await expect(scene.getByTestId("scene-count")).toHaveCount(0);
  await shot(page, "negotiation-favour-round");
  // An offer goes on the table, and is listed there.
  const offer = scene.locator("[data-testid='scene-option'] [data-choice]:not([aria-disabled='true'])").filter({ hasText: /Put it on the table/ });
  expect(await offer.count()).toBeGreaterThan(0);
  await offer.first().click();
  await expect(scene.getByTestId("scene-table-yours")).not.toContainText("nothing yet", { timeout: 15_000 });
  await shot(page, "negotiation-favour-offered");
  await playOut(page, scene, /Put it on the table/);
  await shot(page, "negotiation-favour-result");
  await scene.getByTestId("scene-close").click();
  await expect(scene).toHaveCount(0);
  await page.context().close();
});

test("the plant's second turn is a table at the works, after the hall", async ({ browser }, info) => {
  test.setTimeout(300_000);
  const page = await phone(browser, info);
  await startRun(page, seedFor("works_table_opens_idle"), false);
  const scene = await toScene(page, "table", 14);
  await begin(scene);
  await expect(scene.getByTestId("scene-table-theirs")).toContainText("wants:");
  await noRaw(scene);
  await shot(page, "negotiation-works-round");
  await playOut(page, scene, /Put it on the table/);
  await shot(page, "negotiation-works-result");
  await scene.getByTestId("scene-close").click();
  await expect(scene).toHaveCount(0);
  await page.context().close();
});

test("an envelope comes out, and the members question the player: the faces and the count", async ({ browser }, info) => {
  test.setTimeout(300_000);
  const page = await phone(browser, info);
  await startRun(page, seedFor("hearing_after_an_envelope"), false);
  // The envelope, from the agenda (as e2e/scandal.spec.ts takes it).
  const agenda = await openAgenda(page);
  await agenda.getByText("Take an envelope", { exact: true }).click();
  const open = agenda.getByTestId("verb-talk-take_bribe").getByTestId("verb-talk-open");
  await open.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await open.click();
  const box = page.getByTestId("talk-panel");
  await box.getByTestId("talk-topic-choice.bribe.take").getByRole("button").click();
  await expect(box.getByTestId("talk-outcome")).toContainText(/slipped you an envelope/);
  await box.getByTestId("talk-goodbye").getByRole("button").click();
  await expect(box).toHaveCount(0);
  const scene = await toScene(page, "members", 18);
  await begin(scene);
  const count = scene.getByTestId("scene-count");
  await expect(count).toBeVisible();
  await expect(count).toContainText(/You need \d of \d/);
  await expect(scene.getByTestId("scene-table")).toHaveCount(0);
  expect(await scene.getByTestId("scene-chip").count()).toBeGreaterThan(1);
  await noRaw(scene);
  await shot(page, "hearing-round");
  await playOut(page, scene, null);
  await shot(page, "hearing-result");
  await scene.getByTestId("scene-close").click();
  await expect(scene).toHaveCount(0);
  await page.context().close();
});
