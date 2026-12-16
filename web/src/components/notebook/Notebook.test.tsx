/// <reference types="node" />
// The Notebook (DEC-113) against the engine's views for the pocket
// (../fixtures/pocket/*.json, written by crates/mandate-wasm/tests/pocket_views.rs):
// four tabs and a search; People from the one People query, in the engine's
// sections and order; Places by the engine's rank with its reasons; Town with
// its loose ends; and nothing that counts knowledge (DEC-091).
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { NotebookView } from "../../engine/protocol/NotebookView";
import type { PeopleView } from "../../engine/protocol/PeopleView";
import type { PocketView } from "../../engine/protocol/PocketView";
import type { TownPlacesView } from "../../engine/protocol/TownPlacesView";
import type { SpotView } from "../../engine/protocol/SpotView";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import { Notebook, NotebookTabs } from "./Notebook";
import { reasonText, stanceText } from "./People";

const dir = path.join(
  path.dirname(fileURLToPath(import.meta.url)),
  "../fixtures/pocket",
);
const load = <T,>(name: string) =>
  JSON.parse(readFileSync(path.join(dir, `${name}.json`), "utf8")) as T;

function setup(
  over: {
    notebook?: NotebookView;
    notebook_new?: number;
    people?: PeopleView;
    town?: TownPlacesView;
  } = {},
) {
  const seeNotebook = vi.fn(() => Promise.resolve());
  const loadNotebook = vi.fn(() => Promise.resolve());
  const leaveNotebook = vi.fn();
  const visit = vi.fn(() => Promise.resolve());
  const openTalk = vi.fn(() => Promise.resolve());
  const goToPerson = vi.fn(() => Promise.resolve());
  const openCharacter = vi.fn(() => Promise.resolve());
  const openDecision = vi.fn(() => Promise.resolve());
  const pocket = {
    ...load<PocketView>("pocket"),
    notebook_new: over.notebook_new ?? 0,
  };
  useGame.setState({
    tr: englishTranslator(),
    busy: false,
    notebook: over.notebook ?? load<NotebookView>("notebook"),
    notebookFresh: [],
    people: over.people ?? load<PeopleView>("people"),
    pocket,
    town: over.town ?? load<TownPlacesView>("town"),
    notebookTab: "people",
    notebookQuery: null,
    folds: {},
    seeNotebook,
    loadNotebook,
    leaveNotebook,
    visit,
    openTalk,
    goToPerson,
    quickMode: false,
    openCharacter,
    openDecision,
  });
  render(
    <>
      <NotebookTabs />
      <Notebook />
    </>,
  );
  return {
    seeNotebook,
    loadNotebook,
    leaveNotebook,
    visit,
    openTalk,
    goToPerson,
    openCharacter,
    openDecision,
  };
}

/** Nothing counts knowledge (L8): no meter, no "Not known yet", no "N of M known", no per cent beside a knowledge word. */
function expectNoKnowledgeCount(el: HTMLElement) {
  const text = el.textContent ?? "";
  expect(text).not.toMatch(/[●○]/);
  expect(text).not.toContain("Not known yet");
  expect(text).not.toMatch(/\d+ of \d+ known|known \d+%|\d+% known/i);
  expect(text).not.toContain("⟦");
  expect(text).not.toMatch(/\{\s*\$/);
}

describe("the Notebook", () => {
  it("has one row of four tabs and a search at its end; arrows move along it", () => {
    setup();
    const tabs = screen.getAllByRole("tab");
    expect(tabs.map((t) => t.id)).toEqual([
      "notebook-tab-people",
      "notebook-tab-places",
      "notebook-tab-town",
      "notebook-tab-policies",
    ]);
    expect(tabs.map((t) => t.getAttribute("tabindex"))).toEqual([
      "0",
      "-1",
      "-1",
      "-1",
    ]);
    fireEvent.keyDown(tabs[0] as HTMLElement, { key: "ArrowRight" });
    expect(useGame.getState().notebookTab).toBe("places");
    expect(screen.getByRole("tabpanel").getAttribute("aria-labelledby")).toBe(
      "notebook-tab-places",
    );
    expect(
      screen.getByTestId("notebook-search-open").getAttribute("aria-label"),
    ).toBe("Search the notebook");
  });

  it("People: the engine's sections and order; who matters now open with why, the rest folded with what they hold counted", () => {
    // A person who matters now and is only a name: the fixture world's,
    // else its last such row read so (the note is the engine's sentence;
    // the world moves whenever the engine's first weeks do).
    const loaded = load<PeopleView>("people");
    const nameOnly = { key: "know-person-name-only", args: {} };
    const last = loaded.rows.map((r) => r.group === "now").lastIndexOf(true);
    const people: PeopleView = loaded.rows.some(
      (r) => r.note?.key === nameOnly.key,
    )
      ? loaded
      : {
          ...loaded,
          rows: loaded.rows.map((r, i) =>
            i === last ? { ...r, note: nameOnly } : r,
          ),
        };
    const { goToPerson, openCharacter } = setup({ people });
    const now = within(
      screen.getByTestId("notebook-people-now"),
    ).getAllByTestId("notebook-person");
    expect(now.map((r) => Number(r.getAttribute("data-person")))).toEqual(
      people.rows.filter((r) => r.group === "now").map((r) => r.id),
    );
    // Rows are picked by what they are, not where they sat in one world: the
    // fixture's world moves whenever the engine's first weeks do.
    const rows = people.rows.filter((r) => r.group === "now");
    const at = (i: number) =>
      screen
        .getAllByTestId("notebook-people-now")
        .flatMap((s) => within(s).getAllByTestId("notebook-person"))[
        i
      ] as HTMLElement;
    // Three lines: the name, the stance in a word with its shape and the role, the reason (34 characters at most).
    const first = now[0] as HTMLElement;
    expect(first.textContent).toContain(rows[0]?.name);
    // The stance as the fixture's row holds it (the world moves).
    if (rows[0])
      expect(first.textContent).toContain(
        stanceText(englishTranslator(), rows[0]),
      );
    // The reason is the engine's first, soonest first (a decision due this
    // turn comes before an ask due in nine days), in its short line.
    expect(first.textContent).toMatch(
      /Has asked you for something|An ask needs a word with them|In a decision waiting on you/,
    );
    if (rows[0]?.now[0])
      expect(first.textContent).toContain(
        reasonText(englishTranslator(), rows[0].now[0]),
      );
    // Folded sections: a count, never a share.
    for (const [id, group] of [
      ["notebook-key-figures", "office"],
      ["notebook-people-rest", "rest"],
      ["notebook-people-gone", "gone"],
    ] as const) {
      const n = people.groups.find((g) => g.group === group)?.count ?? 0;
      const fold = screen.getByTestId(id);
      const head = within(fold).getByRole("button", { expanded: false });
      expect(head.textContent).toMatch(new RegExp(`${n}, ${n} people`));
      expect(within(fold).queryAllByTestId("notebook-person")).toHaveLength(0);
    }
    // Opened, someone elsewhere: why now, how they stand, Talk and Go to them, and everything about them.
    const away = rows.findIndex((r) => !r.here);
    const awayRow = rows[away] as (typeof rows)[number];
    expect(away).toBeGreaterThanOrEqual(0);
    fireEvent.click(
      within(at(away)).getAllByRole("button", {
        expanded: false,
      })[0] as HTMLElement,
    );
    const opened = at(away);
    expect(within(opened).getAllByTestId("person-why").length).toBe(
      awayRow.now.length,
    );
    const tr = englishTranslator();
    // Favours either way follow, when there are any (the recorded world's
    // first person away has some since 2026-12-16).
    const favours = [
      ...(awayRow.owes_you > 0 ? [tr.t("ui-owes-you", { n: awayRow.owes_you })] : []),
      ...(awayRow.you_owe > 0 ? [tr.t("ui-you-owe-them", { n: awayRow.you_owe })] : []),
    ];
    expect(within(opened).getByTestId("notebook-standing").textContent).toBe(
      [tr.t(`opinion-${awayRow.opinion_band}`), tr.t(`trust-${awayRow.trust_band}`), ...favours].join(" · "),
    );
    // Go to them (DEC-088, amended 2026-12-09): walked to and talked to there; quick mode opens their place's panel.
    fireEvent.click(
      within(opened).getByRole("button", { name: `Go to them: ${awayRow.name}` }),
    );
    expect(goToPerson).toHaveBeenCalledWith(
      { type: "person", person: awayRow.id },
      { at: awayRow.go?.to?.location, quick: "place" },
    );
    // Someone elsewhere is talked to face to face: no Talk from the list in the default mode; quick mode keeps it.
    expect(
      within(opened).queryByRole("button", { name: `Talk to ${awayRow.name}` }),
    ).toBeNull();
    act(() => useGame.setState({ quickMode: true }));
    fireEvent.click(
      within(at(away)).getByRole("button", { name: `Talk to ${awayRow.name}` }),
    );
    expect(goToPerson).toHaveBeenLastCalledWith({
      type: "person",
      person: awayRow.id,
    });
    fireEvent.click(within(opened).getByTestId("notebook-person-name"));
    expect(openCharacter).toHaveBeenCalledWith(awayRow.id);
    // A person only heard of: the engine's one sentence, no placeholder.
    const heard = rows.findIndex(
      (r) => r.note?.key === "know-person-name-only",
    );
    expect(heard).toBeGreaterThanOrEqual(0);
    // Opened, if the engine's order did not open it already (who matters now is open).
    const toggle = within(at(heard)).getAllByRole("button")[0] as HTMLElement;
    if (toggle.getAttribute("aria-expanded") !== "true") fireEvent.click(toggle);
    expect(within(at(heard)).getByTestId("person-note").textContent).toBe(
      "You only know the name.",
    );
    // Someone here: Talk is the row's action.
    const here = rows.findIndex((r) => r.here && r.can_talk);
    expect(within(at(here)).getByTestId("talk-button")).toBeTruthy();
    // A fold opens on a tap and shows the engine's first twelve, then the rest on asking.
    fireEvent.click(
      within(screen.getByTestId("notebook-people-rest")).getByRole("button", {
        expanded: false,
      }),
    );
    const rest = screen.getByTestId("notebook-people-rest");
    expect(within(rest).getAllByTestId("notebook-person")).toHaveLength(12);
    fireEvent.click(within(rest).getByTestId("show-more"));
    expect(within(rest).getAllByTestId("notebook-person")).toHaveLength(
      people.groups.find((g) => g.group === "rest")?.count ?? 0,
    );
    expectNoKnowledgeCount(document.body);
  });

  it("Places does not wait for the notebook's entries: every place is a button before they arrive, the first in the Tab order", () => {
    setup();
    act(() => useGame.setState({ notebook: null, people: null }));
    fireEvent.click(screen.getByRole("tab", { name: /Places/ }));
    const panel = screen.getByRole("tabpanel", { name: /Places/ });
    const spots = within(panel).getAllByTestId(/^spot-/);
    expect(spots.length).toBeGreaterThan(0);
    // Each list of places is one Tab stop; the first place is one.
    expect(spots[0]?.tabIndex).toBe(0);
  });

  it("Places: what matters now first in the engine's order with its reasons; each neighbourhood a row with how many places, the one you are in open", () => {
    const { visit } = setup();
    fireEvent.click(screen.getByRole("tab", { name: /Places/ }));
    const now = screen.getByTestId("places-now");
    expect(
      within(now)
        .getAllByRole("button")
        .map((b) => b.getAttribute("data-testid")),
    ).toEqual(
      // The fixture world's places that matter now, in the engine's order
      // (the world moves whenever the engine's first weeks do).
      load<TownPlacesView>("town")
        .neighborhoods.flatMap((h) => h.spots)
        .filter((s) => (s.now?.length ?? 0) > 0)
        .sort((a, b) => (a.rank ?? 0) - (b.rank ?? 0))
        .map((s) => `spot-${s.location.kind_key}`),
    );
    expect(now.textContent).toContain("There is something to do here");
    expect(within(now).getByTestId("you-are-here")).toBeTruthy();
    const hoods = screen.getAllByTestId("town-hood");
    const town = load<TownPlacesView>("town");
    expect(hoods).toHaveLength(town.neighborhoods.length);
    // A neighbourhood the player is not in is folded, with how many places;
    // the one they are in is open (which is which is the fixture world's).
    const away = town.neighborhoods.findIndex(
      (h) => h.spots.length > 1 && !h.spots.some((s) => s.here),
    );
    expect(away).toBeGreaterThanOrEqual(0);
    expect(
      within(hoods[away] as HTMLElement).getByRole("button", {
        expanded: false,
      }).textContent,
    ).toContain(
      `${town.neighborhoods[away]?.spots.length}, ${town.neighborhoods[away]?.spots.length} places`,
    );
    const centre = hoods[0] as HTMLElement;
    const folded = within(centre).queryByRole("button", { expanded: false });
    if (town.neighborhoods[0]?.spots.some((s) => s.here))
      expect(folded).toBeNull();
    if (folded) fireEvent.click(folded);
    // A place of the open neighbourhood (one the Now list does not already
    // show) goes there.
    const spot = (
      screen.getAllByTestId("town-hood")[0] as HTMLElement
    ).querySelector<HTMLElement>("[data-testid^='spot-']");
    expect(spot).not.toBeNull();
    fireEvent.click(spot as HTMLElement);
    const kind = spot?.getAttribute("data-testid")?.slice("spot-".length);
    const there = town.neighborhoods[0]?.spots.find(
      (x) => x.location.kind_key === kind,
    );
    expect(visit).toHaveBeenCalledWith(there?.location.location);
    expectNoKnowledgeCount(document.body);
  });

  it("Places: a neighbourhood's places are one line each, its first six shown, then the others on request", () => {
    // The fixture town's first neighbourhood with a dozen places, none of which matters now.
    const base = load<TownPlacesView>("town");
    const h0 = base.neighborhoods[0];
    expect(h0?.spots.length).toBeGreaterThan(0);
    const first = (h0?.spots.find((s) => s.actions.length > 0) ?? h0?.spots[0]) as SpotView;
    const { rank: _rank, ...spot } = { ...first, now: [], here: false };
    const many = Array.from({ length: 10 }, () => ({ ...spot }));
    const town = { ...base, neighborhoods: base.neighborhoods.map((h, i) => (i === 0 ? { ...h, spots: many } : { ...h, spots: h.spots.map((s) => ({ ...s, here: false, now: [] })) })) };
    setup({ town });
    fireEvent.click(screen.getByRole("tab", { name: /Places/ }));
    const hood = screen.getAllByTestId("town-hood")[0] as HTMLElement;
    const folded = within(hood).queryByRole("button", { expanded: false });
    if (folded) fireEvent.click(folded);
    expect(hood.querySelectorAll(".spot")).toHaveLength(6);
    // One line: the kind and what can be done ride on the name's line.
    for (const s of hood.querySelectorAll(".spot")) expect(s.querySelector(".rw-l2")).toBeNull();
    fireEvent.click(within(hood).getByRole("button", { name: "Show the other 4" }));
    expect(hood.querySelectorAll(".spot")).toHaveLength(10);
  });

  it("Town: the card without placeholders, and the loose ends (an arc only heard of is a lead with where)", () => {
    const withLead = load<NotebookView>("notebook-arc-lead");
    setup({ notebook: withLead });
    fireEvent.click(screen.getByRole("tab", { name: /Town/ }));
    expect(screen.getByTestId("town-card")).toBeTruthy();
    fireEvent.click(
      within(screen.getByTestId("notebook-loose-ends")).getByRole("button", {
        expanded: false,
      }),
    );
    expect(screen.getByTestId("arc-lead").textContent).toContain(
      "Something is going on in Orchardfield.",
    );
    expectNoKnowledgeCount(document.body);
  });

  it("search: one flat list grouped by kind; something not known answers with the way to find out", () => {
    setup();
    // A name only one person has, and a neighbourhood the notebook has a gap
    // on, from the fixture's world.
    const rows = load<PeopleView>("people").rows;
    const surname = (n: string) => n.split(" ").pop()?.toLowerCase() ?? "";
    const unique =
      rows
        .map((r) => surname(r.name))
        .find(
          (x) =>
            x.length > 3 &&
            rows.filter((r) => r.name.toLowerCase().includes(x)).length === 1,
        ) ?? "";
    expect(unique).not.toBe("");
    const gapHood = String(
      load<NotebookView>("notebook").gaps[0]?.args.hood ?? "",
    );
    fireEvent.click(screen.getByTestId("notebook-search-open"));
    fireEvent.change(screen.getByTestId("notebook-search"), {
      target: { value: unique },
    });
    expect(screen.queryAllByRole("tab")).toHaveLength(0);
    expect(
      within(screen.getByTestId("notebook-results-people")).getAllByTestId(
        "notebook-person",
      ),
    ).toHaveLength(1);
    fireEvent.change(screen.getByTestId("notebook-search"), {
      target: { value: gapHood.toLowerCase() },
    });
    const gap = screen.getByTestId("notebook-results-gaps");
    expect(gap.textContent).toContain(`Canvass ${gapHood}`);
    fireEvent.change(screen.getByTestId("notebook-search"), {
      target: { value: "zzzz" },
    });
    expect(screen.getByTestId("notebook-results").textContent).toContain(
      "Nothing you know matches “zzzz”.",
    );
    fireEvent.keyDown(screen.getByTestId("notebook-search"), { key: "Escape" });
    expect(screen.getAllByRole("tab")).toHaveLength(4);
  });

  it("looking is seeing: the engine is told once, and again only for something newer", () => {
    const { seeNotebook, loadNotebook } = setup({ notebook_new: 2 });
    expect(loadNotebook).toHaveBeenCalledTimes(1);
    expect(seeNotebook).toHaveBeenCalledTimes(1);
    act(() =>
      useGame.setState({
        pocket: {
          ...(useGame.getState().pocket as PocketView),
          notebook_new: 0,
        },
      }),
    );
    expect(seeNotebook).toHaveBeenCalledTimes(1);
  });
});
