/// <reference types="node" />
// Secrets (E9; ENGAGEMENT §5.4) against the engine's notebook
// (../fixtures/pocket/notebook-secrets.json, written by
// crates/mandate-wasm/tests/secrets.rs): a debt heard of, one known and one
// tipped to the paper. The Town tab's talk lists each; opened, a secret
// offers what the engine says can be done (dig at its odds, tip off the
// press with the chance its subject learns who it was), or says it is out.
import { fireEvent, render, screen, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { NotebookView } from "../../engine/protocol/NotebookView";
import type { PocketView } from "../../engine/protocol/PocketView";
import type { TownPlacesView } from "../../engine/protocol/TownPlacesView";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import { TownTab } from "../TownCard";
import { groupNotebook, itemFacts } from "./notebookModel";

const dir = path.join(path.dirname(fileURLToPath(import.meta.url)), "../fixtures/pocket");
const load = <T,>(name: string) => JSON.parse(readFileSync(path.join(dir, `${name}.json`), "utf8")) as T;

const notebook = load<NotebookView>("notebook-secrets");
const secrets = notebook.sections.flatMap((s) => s.entries).filter((e) => e.subject.type === "secret");

function must<T>(x: T | null | undefined): T {
  if (x === null || x === undefined) throw new Error("missing from the fixture");
  return x;
}

function setup() {
  const fn = () => vi.fn(() => Promise.resolve());
  const perform = vi.fn(() => Promise.resolve(null));
  const goToPerson = fn();
  useGame.setState({
    tr: englishTranslator(),
    busy: false,
    notebook,
    pocket: load<PocketView>("pocket"),
    town: load<TownPlacesView>("town-beliefs"),
    quickMode: true,
    folds: {},
    perform,
    goToPerson,
    visit: fn(),
    loadNotebook: fn(),
  });
  const g = groupNotebook(notebook);
  render(<TownTab items={g.town} leads={g.leads} arcs={[]} />);
  return { perform, goToPerson };
}

describe("secrets in the notebook", () => {
  it("the fixture holds a secret heard of, one known and one out", () => {
    expect(secrets).toHaveLength(3);
    expect(secrets.filter((e) => e.secret?.out)).toHaveLength(1);
    expect(secrets.filter((e) => e.secret?.tip != null)).toHaveLength(1);
    expect(secrets.filter((e) => e.secret?.dig != null)).toHaveLength(2);
  });

  it("a known secret reads what is known; a rumour only its line", () => {
    const tr = englishTranslator();
    const g = groupNotebook(notebook);
    const items = g.town.filter((i) => i.subject.type === "secret");
    const known = must(items.find((i) => i.entry?.secret?.tip != null));
    const heard = must(items.find((i) => i.level === "heard"));
    expect(itemFacts(tr, known).join(" ")).toContain(known.args.creditor ?? "?");
    expect(itemFacts(tr, heard)).toEqual([]);
    for (const i of items) expect(itemFacts(tr, i).join(" ")).not.toContain("⟦");
  });

  it("opened, a secret offers a dig at the engine's odds and a tip with its risk", async () => {
    const { perform, goToPerson } = setup();
    fireEvent.click(screen.getByTestId("fold-head-town-talk"));
    const s = must(must(secrets.find((e) => e.secret?.tip != null)).secret);
    const hidden = s.hidden;
    fireEvent.click(screen.getByTestId(`secret-row-${hidden}`));
    const actions = screen.getByTestId("secret-actions");
    const dig = within(actions).getByTestId(`secret-dig-${hidden}`);
    expect(dig.textContent).toBe(`Dig into it (${s.dig}%)`);
    fireEvent.click(dig);
    expect(perform).toHaveBeenCalledWith({ type: "act", action: { type: "investigate", hidden }, late_night: false });
    expect(actions.textContent).toContain(`${s.tip}% chance`);
    // The tip is a conversation with the reporter at the paper, at its choice.
    const talk = must(s.tip_talk);
    expect(talk.topic).toBe(`choice.tip.${hidden}`);
    fireEvent.click(within(actions).getByTestId(`secret-tip-${hidden}`));
    await vi.waitFor(() => expect(goToPerson).toHaveBeenCalledWith({ type: "person", person: talk.person.id }, { at: talk.here ? null : talk.to.location }));
    expect(actions.textContent).not.toContain("⟦");
  });

  it("a secret that is out says so and offers nothing", () => {
    setup();
    fireEvent.click(screen.getByTestId("fold-head-town-talk"));
    const out = must(must(secrets.find((e) => e.secret?.out)).secret);
    fireEvent.click(screen.getByTestId(`secret-row-${out.hidden}`));
    expect(screen.getByTestId("secret-out").textContent).toBe("It's out");
    expect(screen.queryByTestId(`secret-dig-${out.hidden}`)).toBeNull();
  });
});
