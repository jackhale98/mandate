import { expect, test, type Locator, type Page } from "@playwright/test";
import { quickMode } from "./pocket";

// A career by keyboard alone (DEC-051; REQUIREMENTS UI-001: "Playwright
// keyboard-only and screen-reader-label tests complete a full turn"): no
// pointer from the title to the next morning. Set up a small world, begin a
// career, pick a front page, take an action from Today's agenda, talk to
// someone in office from the Notebook's People, end the turn and read the
// passage. Every stop the keyboard lands on shows a focus ring; a sheet takes
// the keyboard when it opens and gives it back when it closes; Tab stays
// inside a modal dialog. The pointer is never used: only `page.keyboard`.

/** Press `key` (Tab by default) until `target` has the focus; returns how many presses it took. */
async function pressTo(page: Page, target: Locator, max = 80, key = "Tab"): Promise<number> {
  for (let i = 0; i <= max; i++) {
    if ((await target.count()) > 0 && (await target.first().evaluate((el) => el === document.activeElement))) return i;
    if (i < max) await page.keyboard.press(key);
  }
  await expect(target.first()).toBeFocused();
  return max;
}

/** The focused control shows that it is: an outline or a ring drawn as a shadow, on it or on the label round it. */
async function ringed(page: Page) {
  const ring = await page.evaluate(() => {
    const el = document.activeElement as HTMLElement | null;
    if (!el || el === document.body) return "nothing focused";
    for (const x of [el, el.closest("label, .seg") as HTMLElement | null]) {
      if (!x) continue;
      // A ring may be drawn on the element or on its ::after (a row draws it over its whole width).
      for (const s of [getComputedStyle(x), getComputedStyle(x, "::after")]) {
        if ((s.outlineStyle !== "none" && parseFloat(s.outlineWidth) >= 2) || (s.boxShadow !== "none" && s.boxShadow !== "")) return "";
      }
    }
    return `${el.tagName.toLowerCase()} "${(el.getAttribute("aria-label") ?? el.textContent ?? "").trim().slice(0, 40)}" has no focus ring`;
  });
  expect(ring).toBe("");
}

/** Nothing raw on screen. */
async function noRaw(page: Page) {
  await expect(page.locator("body")).not.toContainText("⟦");
}

// Quick mode (DEC-088, amended 2026-12-09): this spec drives the lists' own actions (acting, talking and going
// from a list), which are quick mode's; the default mode's walk-first contract is e2e/walk-first.spec.ts.
test.beforeEach(async ({ page }) => quickMode(page));

test("a turn by keyboard alone: set up, a front page, an action, a conversation, end the turn, the passage", async ({ page }, info) => {
  test.setTimeout(360_000);
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  // Any pointer use fails the test.
  await page.addInitScript(() => {
    for (const t of ["pointerdown", "mousedown", "touchstart"]) window.addEventListener(t, () => ((window as unknown as { __pointer: boolean }).__pointer = true), true);
  });
  await page.goto("./");
  await expect(page.getByTestId("draft-start")).toBeVisible();

  // Set up your country: open the fold, a seed, a small world.
  await pressTo(page, page.getByTestId("setup").locator("summary"));
  await ringed(page);
  if (!(await page.getByTestId("setup").evaluate((d) => (d as HTMLDetailsElement).open))) await page.keyboard.press("Enter");
  const seed = page.getByPlaceholder("e.g. 20260");
  await pressTo(page, seed);
  await ringed(page);
  await page.keyboard.type("3");
  const small = page.locator("input[name='size'][value='small']");
  await pressTo(page, page.locator("input[name='size']:checked"), 20, "Shift+Tab");
  for (let i = 0; i < 3 && !(await small.isChecked()); i++) await page.keyboard.press("ArrowLeft");
  await expect(small).toBeChecked();
  await ringed(page);

  // Begin a career: back up to the front page's one button.
  await pressTo(page, page.getByTestId("draft-start"), 80, "Shift+Tab");
  await ringed(page);
  await page.keyboard.press("Enter");

  // The front pages: the first paper's button.
  const papers = page.getByRole("list", { name: "Front pages" }).getByTestId("draft-opening");
  await expect(papers.first()).toBeVisible({ timeout: 150_000 });
  const pick = papers.first().getByRole("button", { name: /^Begin in / });
  await pressTo(page, pick, 40);
  await ringed(page);
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("town")).toBeVisible({ timeout: 60_000 });
  const endTurn = page.getByRole("button", { name: "End turn" });
  await expect(endTurn).toBeEnabled({ timeout: 30_000 });
  await noRaw(page);

  // Today: the pocket opens from the bar and takes the keyboard.
  const pocketButton = page.getByTestId("pocket-button");
  await pressTo(page, pocketButton);
  await ringed(page);
  await page.keyboard.press("Enter");
  const pocket = page.getByTestId("pocket");
  await expect(pocket).toBeVisible();
  await expect.poll(() => pocket.evaluate((p) => p.contains(document.activeElement))).toBe(true);

  // An action from the agenda: "Take an action", Canvass a neighbourhood, Go.
  const agendaHead = pocket.getByTestId("agenda").locator(":scope > h3 > button.rw-fold-head");
  await pressTo(page, agendaHead);
  await ringed(page);
  if ((await agendaHead.getAttribute("aria-expanded")) !== "true") await page.keyboard.press("Enter");
  await expect(agendaHead).toHaveAttribute("aria-expanded", "true");
  const canvass = pocket.getByRole("radio", { name: "Canvass a neighbourhood" });
  await pressTo(page, pocket.locator("input[name='agenda']").first());
  await ringed(page);
  for (let i = 0; i < 12 && !(await canvass.isChecked()); i++) await page.keyboard.press("ArrowRight");
  await expect(canvass).toBeChecked();
  const goButton = pocket.getByTestId("agenda").getByRole("button", { name: "Go", exact: true });
  await expect(goButton).toBeEnabled({ timeout: 30_000 });
  await pressTo(page, goButton);
  await ringed(page);
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("toast")).toHaveText(/knocked on doors/, { timeout: 30_000 });
  // Told to a screen reader too (the page's live region).
  await expect(page.getByTestId("announcer")).toHaveText(/knocked on doors/);

  // Someone to talk to: the Notebook's People, In office, the first row, Talk.
  if ((await pocket.count()) === 0) {
    await pressTo(page, pocketButton);
    await page.keyboard.press("Enter");
    await expect(pocket).toBeVisible();
  }
  const notebookTab = pocket.getByTestId("pocket-tab-notebook");
  if ((await notebookTab.getAttribute("data-on")) !== "true") {
    await pressTo(page, pocket.getByTestId("pocket-tab-today"));
    await page.keyboard.press("ArrowRight");
    if (info.project.name === "desktop") await page.keyboard.press("Enter");
    await expect(notebookTab).toHaveAttribute("data-on", "true");
  }
  const peopleTab = pocket.getByTestId("notebook-tab-people");
  await pressTo(page, pocket.locator("[role='tab'][data-testid^='notebook-tab-'][tabindex='0']"));
  for (let i = 0; i < 4 && (await peopleTab.getAttribute("aria-selected")) !== "true"; i++) await page.keyboard.press("ArrowLeft");
  await expect(peopleTab).toHaveAttribute("aria-selected", "true");
  const office = pocket.getByTestId("notebook-key-figures");
  const officeHead = office.locator(":scope > h3 > button.rw-fold-head");
  await pressTo(page, officeHead);
  if ((await officeHead.getAttribute("aria-expanded")) !== "true") await page.keyboard.press("Enter");
  const firstRow = office.locator("[data-office='true']").first().locator(":scope > .rw-row > .rw-main");
  await pressTo(page, firstRow);
  await ringed(page);
  await page.keyboard.press("Enter");
  await expect(firstRow).toHaveAttribute("aria-expanded", "true");
  const talkButton = office.locator("[data-office='true']").first().getByTestId("talk-button").last();
  // Opening the row asks the engine for it: Tab skips a button while it is disabled, so wait until it is not.
  await expect(talkButton).toBeEnabled({ timeout: 30_000 });
  await pressTo(page, talkButton, 20);
  await ringed(page);
  await page.keyboard.press("Enter");
  const talk = page.getByRole("dialog", { name: /^Talking with / });
  await expect(talk).toBeVisible();
  // The box has the keyboard; a choice is made with Enter.
  await expect.poll(() => talk.evaluate((d) => d.contains(document.activeElement))).toBe(true);
  await ringed(page);
  const go = talk.getByTestId("talk-go").locator("button.dlg-choice");
  if ((await go.count()) > 0 && (await go.evaluate((el) => el === document.activeElement))) {
    // They are elsewhere: go to them first (free), then talk.
    await page.keyboard.press("Enter");
  }
  const topic = talk.locator("[data-testid^='talk-topic-'] button.dlg-choice:not([aria-disabled='true'])").first();
  await expect(topic).toBeVisible({ timeout: 30_000 });
  await pressTo(page, topic, 20, "ArrowDown");
  await page.keyboard.press("Enter");
  const subjects = talk.getByTestId("talk-subjects");
  if (await subjects.isVisible()) {
    await pressTo(page, subjects.locator("button.dlg-choice:not([aria-disabled])").first(), 20, "ArrowDown");
    await page.keyboard.press("Enter");
  }
  // The reply is read out (a polite live region) and shown in the bubble.
  await expect(page.getByTestId("talk-reply-live")).not.toBeEmpty({ timeout: 15_000 });
  // Leave with Escape; the keyboard comes back out of the box.
  for (let i = 0; i < 4 && (await page.getByTestId("talk-panel").count()) > 0; i++) await page.keyboard.press("Escape");
  await expect(page.getByTestId("talk-panel")).toHaveCount(0);
  await expect.poll(() => page.evaluate(() => document.activeElement !== document.body && document.activeElement !== null)).toBe(true);
  await noRaw(page);

  // Close the pocket (Escape) and end the turn from the bar.
  for (let i = 0; i < 3 && (await pocket.count()) > 0; i++) await page.keyboard.press("Escape");
  await expect(pocket).toHaveCount(0);
  const date = (await page.locator(".gamebar-date strong").textContent()) ?? "";
  await pressTo(page, endTurn);
  await ringed(page);
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("turn-passage")).toBeVisible();
  // The passage is read: how long, and the new date, by the page's live region.
  await expect(page.getByTestId("announcer")).toHaveText(/(later|Next day)\..* \d{4}\.$/, { timeout: 30_000 });
  await expect(page.locator(".gamebar-date strong")).not.toHaveText(date, { timeout: 30_000 });
  await expect(endTurn).toBeEnabled({ timeout: 30_000 });
  await noRaw(page);

  expect(await page.evaluate(() => (window as unknown as { __pointer?: boolean }).__pointer ?? false)).toBe(false);
});

test("a modal dialog holds Tab and gives the keyboard back: Step away, Settings", async ({ page }, info) => {
  test.setTimeout(120_000);
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("./");
  await expect(page.getByTestId("draft-start")).toBeVisible();
  // Settings from the title: Tab goes round it, Escape closes it, the keyboard is back on its button.
  const open = page.getByTestId("open-settings-title");
  await pressTo(page, open, 80);
  await page.keyboard.press("Enter");
  const settings = page.getByRole("dialog", { name: "Settings" });
  await expect(settings).toBeVisible();
  for (let i = 0; i < 25; i++) {
    await page.keyboard.press("Tab");
    expect(await settings.evaluate((d) => d.contains(document.activeElement))).toBe(true);
  }
  await page.keyboard.press("Escape");
  await expect(settings).toHaveCount(0);
  await expect(open).toBeFocused();

  // In a game: the pocket's ⋯ menu, Step away; Tab stays in the question; "Keep going" gives the keyboard back.
  await page.getByPlaceholder("e.g. 20260").fill("4242");
  await page.getByRole("button", { name: "Begin", exact: true }).press("Enter");
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 60_000 });
  await pressTo(page, page.getByTestId("pocket-button"));
  await page.keyboard.press("Enter");
  const more = page.getByTestId("pocket-more");
  await pressTo(page, more);
  await page.keyboard.press("Enter");
  const item = page.getByTestId("open-step-away");
  await pressTo(page, item, 20);
  await page.keyboard.press("Enter");
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toBeVisible();
  await expect(page.getByTestId("step-away-no")).toBeFocused();
  for (let i = 0; i < 6; i++) {
    await page.keyboard.press(i % 2 ? "Shift+Tab" : "Tab");
    expect(await dialog.evaluate((d) => d.contains(document.activeElement))).toBe(true);
  }
  await pressTo(page, page.getByTestId("step-away-no"), 4);
  await page.keyboard.press("Enter");
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => page.evaluate(() => document.activeElement !== document.body && document.activeElement !== null)).toBe(true);
});
