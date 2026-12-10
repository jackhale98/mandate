import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { openPocket } from "./pocket";
import { seedFor } from "./seeds";

// The draft as front pages (DEC-101 §3; STAGED_ARCS A8; the owner's queue of
// 2026-11-26): the title page's one button, Begin a career → the presses roll
// while the engine makes the world and auditions it (sheets land as forks are
// played) → each opening is its town's paper (masthead, headline, the town
// drawn from its layout, the cast, "Your seat") → choose one → turn 1 in that
// town shows the opening's arc on Today with something to do in it (the
// first-beat guarantee). On a phone (390×844) the papers are a carousel: the
// second is reached by a swipe (a scroll of the list) or the arrow keys, and
// chosen there; on a desktop they lie side by side. The world's details come
// from the engine's own fixture of the same seed
// (crates/mandate-wasm/tests/draft.rs). No sideways scroll, every button at
// least 44 px tall. On an iPhone SE (375×667) each paper fits in 560 px.

interface Opening {
  town: number;
  town_name: string;
  stands?: boolean;
  template: string;
}
const here = path.dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(path.resolve(here, "../src/components/fixtures/draft/draft_3.json"), "utf8")) as { openings: Opening[] };

async function noSidewaysScroll(page: Page) {
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(wide).toBeLessThanOrEqual(0);
}

test("title → Begin a career → the presses → the papers → choose the second → turn 1 shows its arc", async ({ page }, info) => {
  test.setTimeout(240_000);
  const phone = info.project.name === "phone";
  if (phone) await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");

  // The title page as a person finds it: the masthead and one button, the setup folded.
  const fold = page.getByTestId("setup");
  if (await fold.evaluate((d) => (d as HTMLDetailsElement).open)) await fold.locator("summary").click();
  await expect(page.getByRole("button", { name: "Begin a career" })).toBeVisible();
  await expect(page.getByPlaceholder("e.g. 20260")).toBeHidden();
  await noSidewaysScroll(page);
  if (phone) await page.screenshot({ path: info.outputPath("title-phone.png") });
  // The fixture's world: set up in the fold.
  await fold.locator("summary").click();
  await page.getByPlaceholder("e.g. 20260").fill("3");
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin a career" }).click();

  // The presses roll at once, while the world is made and auditioned.
  const draft = page.getByTestId("draft");
  await expect(draft).toBeVisible({ timeout: 10_000 });
  await expect(page.getByRole("heading", { name: "The presses are rolling" })).toBeVisible();
  await expect(page.getByTestId("press-sheets").locator("[data-landed='1']").first()).toBeAttached({ timeout: 90_000 });
  if (phone) await page.screenshot({ path: info.outputPath("presses-phone.png") });

  // The papers, best first, as the engine drafted them: a list.
  const list = page.getByRole("list", { name: "Front pages" });
  const papers = list.getByTestId("draft-opening");
  await expect(papers).toHaveCount(fixture.openings.length, { timeout: 120_000 });
  expect(fixture.openings.length).toBe(3);
  for (const [i, o] of fixture.openings.entries()) {
    const p = papers.nth(i);
    await expect(p.getByTestId("paper-town")).toHaveText(o.town_name);
    await expect(p.getByTestId("paper-name")).not.toBeEmpty();
    await expect(p.getByTestId("draft-pitch")).not.toBeEmpty();
    await expect(p.getByTestId("draft-standfirst")).not.toBeEmpty();
    await expect(p.getByTestId("draft-seat")).toContainText(o.stands ? "Running for:" : "Your seat:");
    await expect(p.getByTestId("paper-cast").locator("li").first()).toBeAttached();
  }
  await expect(draft).not.toContainText("⟦");
  await expect(draft).not.toContainText(/score|agency|escalation|visibility|pacing/i);
  // The first town drawn from its layout.
  await expect(papers.first().getByTestId("paper-photo")).toHaveAttribute("data-drawn", "1", { timeout: 60_000 });
  // Each paper pictures its story's own spot (here the hall, the flour mill, the steelworks), found in its town's layout.
  for (const i of fixture.openings.keys()) await expect(papers.nth(i).getByTestId("paper-photo")).toHaveAttribute("data-pictured", "1", { timeout: 60_000 });

  await noSidewaysScroll(page);
  for (const b of await draft.getByRole("button").all()) {
    const box = await b.boundingBox();
    expect(box?.height ?? 0).toBeGreaterThanOrEqual(44);
    expect(box?.width ?? 0).toBeGreaterThanOrEqual(44);
  }

  const pick = fixture.openings[1];
  if (!pick) throw new Error("the fixture drafts fewer than two");
  const second = papers.nth(1);
  const view = page.viewportSize() ?? { width: 390, height: 844 };
  if (phone) {
    await page.screenshot({ path: info.outputPath("papers-phone.png") });
    // A carousel: the first paper about 85% wide, a sliver of the next in view, the third out of it.
    const first = (await papers.first().boundingBox()) ?? { x: 0, width: 0 };
    expect(first.width / view.width).toBeGreaterThan(0.7);
    expect(first.width / view.width).toBeLessThan(0.9);
    expect((await second.boundingBox())?.x ?? 0).toBeLessThan(view.width);
    expect((await papers.nth(2).boundingBox())?.x ?? 0).toBeGreaterThan(view.width);
    // Each page fits what Safari shows of an iPhone 13 (664 px under its bars), so one scroll shows all of it.
    for (const h of await papers.evaluateAll((els) => els.map((e) => e.getBoundingClientRect().height))) expect(h).toBeLessThanOrEqual(664);
    const dots = page.getByTestId("paper-dots").getByRole("button");
    await expect(dots).toHaveCount(fixture.openings.length);
    await expect(dots.first()).toHaveAttribute("aria-current", "true");
    // A swipe: the list scrolls by a paper and snaps to the second.
    await list.evaluate((el) => el.scrollBy({ left: el.clientWidth * 0.6 }));
    await expect(dots.nth(1)).toHaveAttribute("aria-current", "true");
    await expect.poll(async () => Math.round((await second.boundingBox())?.x ?? -1)).toBeLessThan(40);
    // The arrow keys turn the pages too.
    await list.focus();
    await page.keyboard.press("ArrowRight");
    await expect(dots.nth(2)).toHaveAttribute("aria-current", "true");
    await page.keyboard.press("ArrowLeft");
    await expect(dots.nth(1)).toHaveAttribute("aria-current", "true");
    await expect.poll(async () => Math.round((await second.boundingBox())?.x ?? -1)).toBeLessThan(40);
    await noSidewaysScroll(page);
    await page.screenshot({ path: info.outputPath("papers-second-phone.png") });
  } else {
    // Side by side: one row, in the draft's order, all in view; no dots.
    const none = { x: 0, y: 0, width: 0, height: 0 };
    const [a, b, c] = await Promise.all([0, 1, 2].map(async (i) => (await papers.nth(i).boundingBox()) ?? none));
    const [p0, p1, p2] = [a ?? none, b ?? none, c ?? none];
    expect(new Set([p0, p1, p2].map((x) => Math.round(x.y))).size).toBe(1);
    expect(p0.x).toBeLessThan(p1.x);
    expect(p1.x).toBeLessThan(p2.x);
    expect(p2.x + p2.width).toBeLessThanOrEqual(view.width);
    await expect(page.getByTestId("paper-dots")).toBeHidden();
    await page.screenshot({ path: info.outputPath("papers-desktop.png") });
  }

  // Choose the second paper.
  await second.getByRole("button", { name: `Begin in ${pick.town_name}` }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
  await expect(page.locator(".gamebar-sub").first()).toContainText("Turn 0");

  // Turn 1: the opening's arc is on Today, in the chosen town, with something to do in it.
  const pocket = await openPocket(page, "today");
  const row = pocket.locator("[data-testid^='arc-row-']").filter({ hasText: pick.town_name }).filter({ hasText: /to do/i });
  await expect(row.first()).toBeVisible();
  if (phone) await page.screenshot({ path: info.outputPath("turn1-phone.png") });
  await row.first().locator(".rw-main").click();
  const sheet = page.getByTestId("arc-sheet");
  await expect(sheet).toBeVisible();
  await expect(sheet.getByTestId("arc-beats")).toBeVisible();
  await expect(sheet).not.toContainText("⟦");
});

test("the draft can be left, and Begin in the fold still starts at once (the quick start)", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill("3");
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin a career" }).click();
  await expect(page.getByTestId("draft")).toBeVisible({ timeout: 60_000 });
  await page.getByRole("button", { name: "Back" }).click();
  await expect(page.getByRole("button", { name: "Begin", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });
});

test("an iPhone SE (375×667): every paper fits in 560 px, with up to five people, its buttons at least 44 px", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "a short phone's screen");
  test.setTimeout(240_000);
  // About 548–568 px show under Safari's bars on an SE; one scroll should show a whole paper.
  await page.setViewportSize({ width: 375, height: 667 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  const fold = page.getByTestId("setup");
  if (!(await fold.evaluate((d) => (d as HTMLDetailsElement).open))) await fold.locator("summary").click();
  await page.getByPlaceholder("e.g. 20260").fill("3");
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin a career" }).click();
  const draft = page.getByTestId("draft");
  const papers = page.getByRole("list", { name: "Front pages" }).getByTestId("draft-opening");
  await expect(papers).toHaveCount(fixture.openings.length, { timeout: 180_000 });
  await expect(papers.first().getByTestId("paper-photo")).toHaveAttribute("data-drawn", "1", { timeout: 60_000 });
  const heights = () => papers.evaluateAll((els) => els.map((e) => Math.round(e.getBoundingClientRect().height)));
  for (const h of await heights()) expect(h).toBeLessThanOrEqual(560);
  // The cast is one row, so more people make a paper no taller to speak of: the first paper's people
  // copied up to five (the most an arc casts, the developer's), each with a long name and role.
  const cast = papers.first().getByTestId("paper-cast");
  await cast.evaluate((ul) => {
    const first = ul.firstElementChild;
    if (!first) return;
    while (ul.children.length < 5) ul.appendChild(first.cloneNode(true));
    for (const n of ul.querySelectorAll(".paper-person-name")) n.textContent = "Margarethe Vandersloot-Haig";
    for (const r of ul.querySelectorAll(".paper-person-role")) r.textContent = "Business association chair";
  });
  expect(await cast.evaluate((ul) => new Set([...ul.children].map((li) => Math.round(li.getBoundingClientRect().top))).size)).toBe(1);
  // Each name and role stays within its own column.
  const spill = await cast.evaluate((ul) =>
    [...ul.querySelectorAll(".paper-person")].flatMap((li) => {
      const box = li.getBoundingClientRect();
      return [...li.children].map((c) => c.getBoundingClientRect()).filter((r) => r.left < box.left - 0.5 || r.right > box.right + 0.5);
    }).length,
  );
  expect(spill).toBe(0);
  for (const h of await heights()) expect(h).toBeLessThanOrEqual(560);
  await noSidewaysScroll(page);
  for (const b of await draft.getByRole("button").all()) {
    const box = await b.boundingBox();
    expect(box?.height ?? 0).toBeGreaterThanOrEqual(44);
    expect(box?.width ?? 0).toBeGreaterThanOrEqual(44);
  }
  await page.screenshot({ path: info.outputPath("papers-iphone-se.png") });
});

// A five-person paper (the developer's: the builder, a tenant, a neighbour, the broker and a member)
// on both phones the owner checks: an iPhone 13 (390×844, 664 px under Safari's bars) and an SE
// (375×667, 560 px). A cast of five goes in one row, and when a page would still be taller than the
// screen its picture is cropped lower; no person and no line of the story is dropped. Then the page is
// pushed past any draft found (seeds 1–100, small and medium: 684 px at most before this change) with
// a sixth person and the standfirst twice over, and must still fit, nothing reaching past its foot.
test("a paper with five people fits an iPhone 13 and an SE, and a longer one still fits", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "the phones' screens");
  test.setTimeout(240_000);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  const fold = page.getByTestId("setup");
  if (!(await fold.evaluate((d) => (d as HTMLDetailsElement).open))) await fold.locator("summary").click();
  await page.getByPlaceholder("e.g. 20260").fill(seedFor("draft_paper_with_five_people"));
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin a career" }).click();
  const papers = page.getByRole("list", { name: "Front pages" }).getByTestId("draft-opening");
  await expect(papers).toHaveCount(3, { timeout: 180_000 });
  await expect(page.getByTestId("draft")).not.toContainText("⟦");
  const counts = await papers.evaluateAll((els) => els.map((e) => e.querySelectorAll(".paper-person").length));
  const five = counts.findIndex((n) => n >= 5);
  expect(five).toBeGreaterThanOrEqual(0);
  const paper = papers.nth(five);
  await expect(paper.getByTestId("paper-photo")).toHaveAttribute("data-drawn", "1", { timeout: 60_000 });
  // How tall each paper is, and how far anything in it reaches below its foot (never past it).
  const measure = () =>
    papers.evaluateAll((els) =>
      els.map((e) => {
        const box = e.getBoundingClientRect();
        const reach = Math.max(...[...e.querySelectorAll("*")].map((c) => c.getBoundingClientRect().bottom));
        return { h: Math.round(box.height), spill: Math.round(reach - box.bottom) };
      }),
    );
  const fits = async (limit: number) => {
    for (const m of await measure()) {
      expect(m.h).toBeLessThanOrEqual(limit);
      expect(m.spill).toBeLessThanOrEqual(0);
    }
    // The people in one row, each name and role within its column.
    const cast = paper.getByTestId("paper-cast");
    expect(await cast.evaluate((ul) => new Set([...ul.children].map((li) => Math.round(li.getBoundingClientRect().top))).size)).toBe(1);
    const out = await cast.evaluate((ul) =>
      [...ul.querySelectorAll(".paper-person")].flatMap((li) => {
        const box = li.getBoundingClientRect();
        return [...li.children].map((c) => c.getBoundingClientRect()).filter((r) => r.left < box.left - 0.5 || r.right > box.right + 0.5);
      }).length,
    );
    expect(out).toBe(0);
    await noSidewaysScroll(page);
  };
  await paper.scrollIntoViewIfNeeded();
  await fits(664);
  await paper.screenshot({ path: info.outputPath("five-iphone-13.png") });
  await page.setViewportSize({ width: 375, height: 667 });
  await fits(560);
  await paper.screenshot({ path: info.outputPath("five-iphone-se.png") });
  // Longer than any draft: a sixth person and the standfirst twice over. The picture gives way.
  await paper.evaluate((li) => {
    const ul = li.querySelector("[data-testid='paper-cast']");
    const first = ul?.firstElementChild;
    if (ul && first) ul.appendChild(first.cloneNode(true));
    const p = li.querySelector("[data-testid='draft-standfirst']");
    if (p) p.textContent = `${p.textContent ?? ""} ${p.textContent ?? ""}`;
  });
  await fits(560);
  await page.setViewportSize({ width: 390, height: 844 });
  await fits(664);
  await paper.screenshot({ path: info.outputPath("longer-iphone-13.png") });
  await expect(paper.getByTestId("paper-photo")).toBeVisible();
});
