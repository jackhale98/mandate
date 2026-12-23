/// <reference types="node" />
// What the player believes (FA4: FALLIBLE_ANSWERS §4, §10; POWER_SHAPES §4)
// against the engine's views (../fixtures/pocket/*-beliefs.json, written by
// crates/mandate-wasm/tests/beliefs.rs): a home town where three people said
// who runs things (two agree on one name, one says another) and a fourth
// claim was shown wrong by lobbying; the rival said by one person not to be
// running and by another to be after the player's seat; and two things said about a townsman. The card shows the believed shape and
// holder with a confidence word, every claim with who said it and how well
// placed they are, the refuted claim struck through; nothing counts.
import { fireEvent, render, screen, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { NotebookView } from "../../engine/protocol/NotebookView";
import type { PeopleView } from "../../engine/protocol/PeopleView";
import type { PocketView } from "../../engine/protocol/PocketView";
import type { TownPlacesView } from "../../engine/protocol/TownPlacesView";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import { claimText, sourceText } from "./Beliefs";
import { Notebook, NotebookTabs } from "./Notebook";

const dir = path.join(path.dirname(fileURLToPath(import.meta.url)), "../fixtures/pocket");
const load = <T,>(name: string) => JSON.parse(readFileSync(path.join(dir, `${name}.json`), "utf8")) as T;

const town = load<TownPlacesView>("town-beliefs");
const notebook = load<NotebookView>("notebook-beliefs");
const people = load<PeopleView>("people-beliefs");

/** The person the notebook holds gossip on (an entry on a person with a belief). */
function gossipedPerson(): number {
  let found = -1;
  const walk = (x: unknown) => {
    if (Array.isArray(x)) x.forEach(walk);
    else if (x && typeof x === "object") {
      const o = x as Record<string, unknown>;
      const subject = o.subject as { type?: string; person?: number } | undefined;
      if (subject?.type === "person" && o.belief && found < 0) found = subject.person ?? -1;
      Object.values(o).forEach(walk);
    }
  };
  walk(notebook);
  return found;
}

function setup(tab: "people" | "town", over: { town?: TownPlacesView } = {}) {
  const fn = () => vi.fn(() => Promise.resolve());
  useGame.setState({
    tr: englishTranslator(),
    busy: false,
    notebook,
    notebookFresh: [],
    people,
    pocket: { ...load<PocketView>("pocket"), notebook_new: 0 },
    town: over.town ?? town,
    notebookTab: tab,
    notebookQuery: null,
    folds: {},
    seeNotebook: fn(),
    loadNotebook: fn(),
    leaveNotebook: vi.fn(),
    visit: fn(),
    openTalk: fn(),
    goToPerson: fn(),
    quickMode: false,
    openCharacter: fn(),
    openDecision: fn(),
  });
  render(
    <>
      <NotebookTabs />
      <Notebook />
    </>,
  );
}

/** No number for knowledge, no placeholder, no raw key (§10.2). */
function expectWordsOnly(el: HTMLElement) {
  const text = el.textContent ?? "";
  expect(text).not.toMatch(/\d+ ?%|0\.\d/);
  expect(text).not.toContain("⟦");
  expect(text).not.toMatch(/\{\s*\$/);
  expect(text).not.toMatch(/\b(claim|closeness|confidence|refuted|shape)-[a-z_-]+/);
}

describe("what the player believes", () => {
  const power = town.character?.power;

  it("the fixture is a belief with disagreement, a refuted claim and sources", () => {
    expect(power?.shape).toBeTruthy();
    expect(power?.belief.disagree).toBe(true);
    expect(power?.belief.claims.some((c) => c.refuted)).toBe(true);
    expect(power?.belief.claims.every((c) => c.sources.length > 0)).toBe(true);
  });

  it("Town: the believed shape and holder with a confidence word; every claim with who said it", () => {
    setup("town");
    const card = screen.getByTestId("town-power");
    const tr = englishTranslator();
    expect(card.getAttribute("data-shape")).toBe(power?.shape);
    expect(within(card).getByTestId("town-power-shape").textContent).toBe(tr.t(power?.name_key ?? ""));
    expect(within(card).getAllByTestId("belief-confidence")[0]?.textContent).toBe(tr.t(`confidence-${power?.confidence}`));
    expect(within(card).getByTestId("town-power-holders").textContent).toContain(power?.holders[0]?.name ?? "?");
    // The claims are folded; opened, the belief comes first and the refuted claim last.
    expect(within(card).queryByTestId("town-power-belief")).toBeNull();
    fireEvent.click(within(card).getByTestId("fold-head-town-power-claims"));
    const list = within(card).getByTestId("town-power-belief");
    expect(within(list).getByTestId("belief-disagree").textContent).toBe("People disagree");
    const claims = within(list).getAllByTestId("belief-claim");
    expect(claims).toHaveLength(power?.belief.claims.length ?? 0);
    expect(claims[0]?.getAttribute("data-believed")).toBe("true");
    expect(claims.filter((c) => c.getAttribute("data-believed") === "true")).toHaveLength(1);
    const refuted = claims.filter((c) => c.getAttribute("data-refuted") === "true");
    expect(refuted).toHaveLength(1);
    const struck = within(refuted[0] as HTMLElement).getByTestId("belief-claim-text");
    expect(struck.tagName).toBe("S");
    expect(within(refuted[0] as HTMLElement).getByTestId("belief-refuted").textContent).toContain("Shown wrong: lobbying them moved nobody");
    // A refuted claim carries no confidence word; the others do.
    expect(within(refuted[0] as HTMLElement).queryByTestId("belief-confidence")).toBeNull();
    // Each source: who said it, their role, how well placed they are, when.
    const first = power?.belief.claims[0];
    const sources = within(claims[0] as HTMLElement).getAllByTestId("belief-source");
    expect(sources).toHaveLength(first?.sources.length ?? 0);
    first?.sources.forEach((s, i) => {
      expect(sources[i]?.textContent).toBe(sourceText(tr, s));
      expect(sources[i]?.textContent).toContain(s.person?.name ?? "?");
      expect(sources[i]?.textContent).toMatch(/well placed to know|might have heard|far from it/);
    });
    if (first) expect(claims[0]?.textContent).toContain(claimText(tr, first));
    expectWordsOnly(card);
  });

  it("Town: the rival's plan reads the belief, with its confidence and who said it", () => {
    // Two people disagree: the seat named by the one believed.
    setup("town");
    const plan = town.character?.rival_plan;
    expect(plan?.key).toBe("rival-plan-seat");
    expect(plan?.belief?.claims.map((c) => c.key)).toEqual(["claim-not-standing", "claim-stands"]);
    const line = screen.getByTestId("town-rival-plan");
    expect(line.textContent).toContain(`${town.character?.rival?.name} means to run for your seat in ward ${plan?.post?.constituency_number}.`);
    expect(within(line).getByTestId("belief-confidence").textContent).toBe("One person says");
    fireEvent.click(screen.getByTestId("fold-head-town-rival-claims"));
    const beliefs = screen.getByTestId("town-rival-belief");
    for (const claim of plan?.belief?.claims ?? []) expect(beliefs.textContent).toContain(claim.sources[0]?.person?.name ?? "?");
    expectWordsOnly(screen.getByTestId("town-rival"));
  });

  it("Town: a rival said not to be running reads so", () => {
    // The first claim alone, believed.
    const view = structuredClone(town);
    const plan = view.character?.rival_plan;
    const claim = plan?.belief?.claims[0];
    if (!plan?.belief || !claim) throw new Error("the fixture has the rival's claims");
    Object.assign(plan, { key: "rival-plan-not-standing", post: null });
    Object.assign(plan.belief, { claims: [{ ...claim, believed: true }], disagree: false });
    setup("town", { town: view });
    const line = screen.getByTestId("town-rival-plan");
    expect(line.textContent).toContain(`${view.character?.rival?.name} doesn't mean to run again.`);
    expect(within(line).getByTestId("belief-confidence").textContent).toBe("One person says");
    fireEvent.click(screen.getByTestId("fold-head-town-rival-claims"));
    const source = within(screen.getByTestId("town-rival-belief")).getByTestId("belief-source");
    expect(source.textContent).toContain(claim.sources[0]?.person?.name ?? "?");
    expectWordsOnly(screen.getByTestId("town-rival"));
  });

  it("People: what people say about a person, with who said it", () => {
    setup("people");
    const id = gossipedPerson();
    expect(id).toBeGreaterThan(0);
    for (const head of screen.queryAllByRole("button", { expanded: false }).filter((b) => b.classList.contains("rw-fold-head"))) fireEvent.click(head);
    const row = screen.getAllByTestId("notebook-person").find((r) => r.getAttribute("data-person") === String(id)) as HTMLElement;
    expect(row).toBeTruthy();
    fireEvent.click(within(row).getAllByRole("button")[0] as HTMLElement);
    const gossip = within(row).getByTestId("person-gossip");
    expect(gossip.textContent).toContain("What people say");
    const claims = within(gossip).getAllByTestId("belief-claim");
    expect(claims.map((c) => within(c).getByTestId("belief-claim-text").textContent)).toEqual(
      expect.arrayContaining(["Has something to hide", expect.stringMatching(/^Owes \S+/)]),
    );
    for (const c of claims) expect(within(c).getAllByTestId("belief-source")[0]?.textContent).toMatch(/\(.+\), (well placed to know|might have heard|far from it) · /);
    expectWordsOnly(gossip);
  });

  it("a town whose every claim was shown wrong says only that someone runs things", () => {
    const character = town.character;
    if (!character || !power) throw new Error("the fixture town has a character and a power belief");
    const none: TownPlacesView = {
      ...town,
      character: {
        ...character,
        power: { ...power, shape: null, name_key: null, holders: [], family: null, confidence: null, belief: { ...power.belief, disagree: false, claims: power.belief.claims.filter((c) => c.refuted) } },
      },
    };
    setup("town", { town: none });
    const card = screen.getByTestId("town-power");
    expect(within(card).getByTestId("town-power-unknown").textContent).toBe("Someone runs things here — ask around.");
    expect(within(card).queryByTestId("town-power-holders")).toBeNull();
  });
});
