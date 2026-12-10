import { expect, test, type Locator, type Page } from "@playwright/test";
import { officeFigures, openPeople, openPocket, pocketMenu, showPlaces } from "./pocket";

// What a screen reader hears at the key moments (DEC-051), read from the
// browser's accessibility tree (role queries and ARIA snapshots): the
// headings, the landmarks, the dialogs' names, the live announcements, and
// that the canvas street and rooms have text: every person standing in the
// street is in the street's list, every hotspot of a room is a named button
// and the room's List names who is there. A smoke test for the owner's
// VoiceOver/TalkBack playtest (docs/development/A11Y_PLAYTEST.md), not a
// substitute for it.

interface Probes {
  __townStreet?: { view: { scene: { standing: { key: string }[] } } } | null;
  __interior?: { hotspots: string[]; people: { key: string; label: string | null; extra: boolean }[] } | null;
}

const begin = async (page: Page, seed: string) => {
  await page.goto("./");
  await page.getByPlaceholder("e.g. 20260").fill(seed);
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin", exact: true }).click();
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 60_000 });
  await expect(page.locator(".town-street-stage[data-ready='1']")).toBeVisible({ timeout: 30_000 });
};

/** A control's accessible name holds no decoration read aloud (arrows, triangles) and no raw key. */
async function cleanNames(scope: Locator) {
  const names = await scope.evaluate((root) =>
    [...root.querySelectorAll("button, [role='button'], a")].map((b) => (b.getAttribute("aria-label") ?? b.textContent ?? "").trim()),
  );
  const snap = await scope.ariaSnapshot();
  expect(snap).not.toMatch(/button "[▶→▲▼◆]/);
  expect(snap).not.toContain("⟦");
  for (const n of names) expect(n, "a control with no name").not.toBe("");
}

test.beforeEach(async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
});

test("the title and the front pages read as a page: a heading, the one button, the papers as a list", async ({ page }) => {
  test.setTimeout(240_000);
  await page.goto("./");
  await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);
  await expect(page.getByRole("button", { name: "Begin a career" })).toBeVisible();
  const fold = page.getByTestId("setup");
  if (!(await fold.evaluate((d) => (d as HTMLDetailsElement).open))) await fold.locator("summary").click();
  // The fold's sign (+/−) is drawn, not read.
  expect(await fold.locator("summary").ariaSnapshot()).not.toMatch(/[+−]\s*$/m);
  await page.getByPlaceholder("e.g. 20260").fill("3");
  await page.getByText("Small", { exact: true }).click();
  await page.getByRole("button", { name: "Begin a career" }).click();
  // The presses are a status that is read as it changes.
  await expect(page.getByRole("status").filter({ hasText: /presses/i }).or(page.getByTestId("draft-progress"))).toBeVisible();
  const list = page.getByRole("list", { name: "Front pages" });
  const papers = list.getByTestId("draft-opening");
  await expect(papers).toHaveCount(3, { timeout: 150_000 });
  for (const paper of await papers.all()) {
    await expect(paper).toHaveRole("listitem");
    await expect(paper.getByRole("heading").first()).toBeAttached();
    await expect(paper.getByRole("button", { name: /^Begin in / })).toBeAttached();
  }
  await cleanNames(list);
});

test("the town: landmarks, headings, the bar's date, the pocket by heading, a conversation, the passage told", async ({ page }, info) => {
  test.setTimeout(240_000);
  if (info.project.name === "phone") await page.setViewportSize({ width: 390, height: 844 });
  await begin(page, "31337");

  // The screen: a main named by the town (its level-1 heading), the street described, the bar a navigation.
  const main = page.getByRole("main");
  await expect(main).toHaveAccessibleName(/.+/);
  await expect(main.getByRole("heading", { level: 1 })).toBeAttached();
  await expect(page.getByRole("application", { name: /Places tab/ })).toBeVisible();
  const bar = page.getByRole("navigation", { name: "Game" });
  // The day is read in full on a phone too (it is shown short there).
  expect(await bar.ariaSnapshot()).toMatch(/[A-Z][a-z]+ \d{1,2}, \d{4}/);
  await expect(bar.getByRole("button", { name: "End turn" })).toBeVisible();
  await expect(bar.getByRole("img", { name: /slots? left/ })).toBeVisible();

  // The pocket: a complementary landmark; Today is a heading over its sections' headings; rows read as sentences.
  const pocket = await openPocket(page, "today");
  await expect(pocket).toHaveRole("complementary");
  await expect(pocket.getByRole("heading", { name: "Today", level: 2 })).toBeAttached();
  expect(await pocket.getByRole("heading", { level: 3 }).count()).toBeGreaterThan(0);
  // A row's name is what it shows, its title first, its lines told apart by stops (unseen).
  for (const row of await pocket.locator(".rw-main").all()) {
    const title = ((await row.locator(".rw-title").textContent()) ?? "").replace(/[.,]\s*$/, "").trim();
    const name = (await row.evaluate((b) => b.textContent ?? "")).replace(/\s+/g, " ");
    expect(name.startsWith(title), `${name} starts with ${title}`).toBe(true);
    expect(await row.getAttribute("aria-label")).toBeNull();
  }
  await cleanNames(pocket);

  // A conversation: a dialog named for who; its choices a list; the reply read politely. The default mode
  // (DEC-051's promise: every action by lists, walking first, DEC-088 amended 2026-12-09): "Go to them"
  // goes there and the talk opens at them; Talk when they are here.
  await openPeople(page);
  const first = officeFigures(pocket).first();
  if ((await first.getByTestId("talk-button").count()) > 0) await first.getByTestId("talk-button").first().click();
  else await first.getByRole("button", { name: /^Go to them: / }).click();
  const talk = page.getByRole("dialog", { name: /^Talking with / });
  await expect(talk).toBeVisible();
  await expect.poll(() => talk.evaluate((d) => d.contains(document.activeElement))).toBe(true);
  await expect(talk.getByRole("list", { name: "What to say" })).toBeVisible();
  await cleanNames(talk);
  const go = talk.getByTestId("talk-go").locator("button.dlg-choice");
  if ((await go.count()) > 0) await go.click();
  const topic = talk.locator("[data-testid^='talk-topic-'] button.dlg-choice:not([aria-disabled='true'])").first();
  await expect(topic).toBeVisible({ timeout: 30_000 });
  await topic.click();
  const subjects = talk.getByTestId("talk-subjects");
  if (await subjects.isVisible()) await subjects.locator("button.dlg-choice:not([aria-disabled])").first().click();
  const reply = page.getByTestId("talk-reply-live");
  await expect(reply).toHaveAttribute("aria-live", "polite");
  await expect(reply).toHaveText(/^[^:]+: .+/, { timeout: 15_000 });
  await page.keyboard.press("Escape");
  for (let i = 0; i < 3 && (await page.getByTestId("talk-panel").count()) > 0; i++) await page.keyboard.press("Escape");
  await expect(page.getByTestId("talk-panel")).toHaveCount(0);

  // The town map: a modal dialog with a name; the map's places are named buttons.
  for (let i = 0; i < 3 && (await page.getByTestId("pocket").count()) > 0; i++) await page.keyboard.press("Escape");
  await page.getByTestId("town-map-button").click();
  const map = page.getByRole("dialog", { name: /tap a place/ });
  await expect(map).toBeVisible();
  await expect(map.getByRole("img", { name: /Places tab/ })).toBeVisible();
  expect(await map.locator("button[data-hotspot]").evaluateAll((bs) => bs.every((b) => (b.getAttribute("aria-label") ?? "").length > 0))).toBe(true);
  await page.keyboard.press("Escape");
  await expect(map).toHaveCount(0);

  // The turn's passage is told by the page's one live region: how long, and the new date.
  const announcer = page.getByRole("status").and(page.getByTestId("announcer"));
  await expect(announcer).toHaveAttribute("aria-live", "polite");
  await page.getByRole("button", { name: "End turn" }).click();
  await expect(announcer).toHaveText(/(later|Next day)\..* \d{4}\.$/, { timeout: 30_000 });
  await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 30_000 });

  // Settings and Step away: dialogs with names.
  await (await pocketMenu(page)).getByTestId("open-settings").click();
  await expect(page.getByRole("dialog", { name: "Settings" })).toBeVisible();
  await page.keyboard.press("Escape");
  await (await pocketMenu(page)).getByTestId("open-step-away").click();
  await expect(page.getByRole("alertdialog")).toHaveAccessibleName(/.+/);
  await expect(page.getByRole("alertdialog")).toHaveAccessibleDescription(/.+/);
  await page.getByTestId("step-away-no").click();
});

test("the canvas has text: the street's people are in its list; a room's hotspots are named buttons and its List names who is there", async ({ page }) => {
  test.setTimeout(240_000);
  await begin(page, "31337");

  // Go to the streets of the first neighbourhood (the Places tab): its panel lists who stands about.
  const pocket = await showPlaces(page);
  await pocket.getByTestId("spot-streets").first().click();
  const panel = page.getByTestId("place-panel");
  await expect(panel.getByTestId("you-are-here-panel")).toBeVisible({ timeout: 30_000 });
  await expect(panel).toHaveRole("complementary");
  await expect(panel.getByRole("heading", { level: 2 }).first()).toBeVisible();
  // Everyone standing in the street (drawn on the canvas) can be talked to from the list.
  await expect.poll(() => page.evaluate(() => ((window as unknown as Probes).__townStreet?.view.scene.standing.length ?? -1) >= 0)).toBe(true);
  await page.waitForTimeout(1500);
  const standing = await page.evaluate(() => (window as unknown as Probes).__townStreet?.view.scene.standing.length ?? 0);
  const talkable = await panel.getByTestId("people-here").getByTestId("talk-button").count();
  expect(talkable).toBeGreaterThanOrEqual(standing);
  await cleanNames(panel);
  await page.keyboard.press("Escape");

  // A room: the Places tab walks into the town hall.
  await showPlaces(page);
  await page.getByTestId("spot-town_hall").click();
  await expect(page.locator("[data-testid='interior'][data-ready='1']")).toBeVisible({ timeout: 60_000 });
  const room = page.getByTestId("interior");
  await expect(room.getByRole("application", { name: /^Inside / })).toBeVisible();
  await expect(page.getByTestId("interior-announce")).toHaveText(/.+/);
  // Every hotspot is a named button; the door too.
  const probe = await page.evaluate(() => {
    const w = (window as unknown as Probes).__interior;
    return { hotspots: w?.hotspots ?? [], people: (w?.people ?? []).filter((p) => !p.extra && p.label).map((p) => p.label as string) };
  });
  expect(probe.hotspots.length).toBeGreaterThan(0);
  for (const id of probe.hotspots) {
    const b = room.locator(`button.interior-spot-tag[data-hotspot='${id}']`);
    await expect(b).toHaveAccessibleName(/\S/);
    expect(await b.getAttribute("aria-hidden")).toBeNull();
  }
  const door = room.locator("button.interior-door-tag");
  await expect(door).toHaveAccessibleName(/\S/);
  expect(await door.getAttribute("aria-hidden")).toBeNull();
  // Who is there: each person's tag is a named button, and the room's List names them too.
  for (const name of probe.people) await expect(room.getByRole("button", { name: new RegExp(`^${name}`) })).toBeAttached();
  await room.getByTestId("interior-list").click();
  const list = page.getByTestId("place-panel");
  await expect(list).toBeVisible();
  for (const name of probe.people) await expect(list).toContainText(name);
  await cleanNames(list);
});
