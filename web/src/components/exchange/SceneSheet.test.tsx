/// <reference types="node" />
// The scene's screen (X2) against the engine's own views (fixtures/exchange/*.json,
// written by crates/mandate-wasm/tests/scene_views.rs): on offer, a round and the
// result; staged and as a plain list. Nothing raw on screen; every line's
// accessible name is its label and its tags in words; the keyboard plays it.
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { ArcSceneView } from "../../engine/protocol/ArcSceneView";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import { SceneSheet } from "./SceneSheet";
import { useSettings } from "../../state/settings";
import { sceneKey, useScene } from "./sceneStore";
import { arrows } from "./sceneText";

const dir = path.join(path.dirname(fileURLToPath(import.meta.url)), "../fixtures/exchange");
const load = (name: string) => JSON.parse(readFileSync(path.join(dir, `${name}.json`), "utf8")) as ArcSceneView;

/** The scene on screen; `plain` is the scene's own switch ("settings": left unflipped, the Settings decide). */
function setup(v: ArcSceneView, plain: boolean | "settings" = false) {
  const calls = { begin: vi.fn(() => Promise.resolve()), say: vi.fn(() => Promise.resolve()), leave: vi.fn(() => Promise.resolve()), close: vi.fn() };
  useGame.setState({ tr: englishTranslator(), busy: false });
  const plainFor = plain === "settings" ? {} : { [sceneKey(v)]: plain };
  useScene.setState({ open: { arc: v.arc, beat: v.beat }, view: v, plainFor, said: {}, ...calls });
  render(<SceneSheet />);
  return calls;
}

const clean = (el: HTMLElement) => {
  const text = el.textContent ?? "";
  expect(text).not.toContain("⟦");
  expect(text).not.toMatch(/\b(exchange|ui)-[a-z]/);
};

describe("the scene's screen", () => {
  afterEach(() => useScene.setState({ open: null, view: null }));

  it("offers the debate with its day and its place, and turns up from there", () => {
    const v = load("open");
    const c = setup(v);
    const scene = screen.getByTestId("scene");
    expect(scene.dataset.phase).toBe("open");
    clean(scene);
    expect(screen.getByTestId("scene-offer").textContent).toMatch(/debate/);
    fireEvent.click(screen.getByTestId("scene-begin"));
    expect(c.begin).toHaveBeenCalled();
  });

  it("a press on 'Take your place' while the game is still saving is kept, and turns up once", async () => {
    const real = useScene.getInitialState().begin;
    const v = load("open");
    setup(v);
    const command = vi.fn(() => Promise.resolve(null));
    act(() => {
      useGame.setState({ command, busy: true });
      useScene.setState({ begin: real, refresh: () => Promise.resolve() });
    });
    const begin = screen.getByTestId("scene-begin");
    expect(begin.getAttribute("aria-disabled")).toBeNull();
    fireEvent.click(begin);
    fireEvent.click(begin);
    await act(() => Promise.resolve());
    expect(command).not.toHaveBeenCalled();
    await act(async () => {
      useGame.setState({ busy: false });
      await Promise.resolve();
    });
    expect(command).toHaveBeenCalledTimes(1);
    const sent = JSON.stringify(command.mock.calls[0]);
    expect(sent).toContain('"type":"begin"');
  });

  it("a crowd shows the faces in the room; an interview, two people across a desk (EXCHANGE_SCENES §17)", () => {
    const v = load("round");
    expect(v.layout).toBe("crowd");
    setup(v);
    expect(screen.getByTestId("scene").dataset.layout).toBe("crowd");
    if (v.room.length > 0) expect(screen.getByTestId("scene-room-faces").children).toHaveLength(v.room.length);
    expect(screen.queryByTestId("scene-desk")).toBeNull();
    cleanup();
    setup({ ...v, layout: "interview" });
    expect(screen.getByTestId("scene").dataset.layout).toBe("interview");
    expect(screen.getByTestId("scene-desk")).toBeTruthy();
    expect(screen.queryByTestId("scene-room-faces")).toBeNull();
    // Two faces: the other side's and the player's.
    expect(screen.getAllByTestId("talk-portrait")).toHaveLength(2);
  });

  it("shows a round: the strip, the prompt, every line with whom it lands with and what it risks", () => {
    const v = load("round");
    const c = setup(v);
    const scene = screen.getByTestId("scene");
    clean(scene);
    const chips = within(screen.getByRole("list", { name: "Who is listening" })).getAllByRole("listitem");
    expect(chips).toHaveLength(v.groups.length);
    for (const chip of chips) expect(chip.getAttribute("aria-label")).toMatch(/: /);
    const rows = screen.getAllByTestId("scene-option");
    expect(rows).toHaveLength(v.options.length);
    v.options.forEach((o, i) => {
      const b = within(rows[i] as HTMLElement).getAllByRole("button")[0] as HTMLElement;
      // Named by what it shows (WCAG 2.5.3), then its tags in words, its chance and its cost (unseen).
      expect(b.getAttribute("aria-label")).toBeNull();
      const name = b.textContent ?? "";
      expect(name.startsWith(String(i + 1))).toBe(true);
      expect(name).toMatch(/\. /);
      if (o.chance !== null) expect(name).toContain(`${o.chance}% chance`);
      for (const t of o.tags) expect((rows[i] as HTMLElement).textContent).toContain(arrows(t));
    });
    // The safe line is there; at most one locked line, folded under its control.
    expect(rows.filter((r) => r.dataset.safe === "true")).toHaveLength(1);
    expect(screen.queryAllByTestId("scene-locked").length).toBeLessThanOrEqual(1);
    // Digits choose; Right arrow opens a line's detail, Left arrow leaves it.
    const list = screen.getByTestId("scene-options");
    const first = within(rows[0] as HTMLElement).getAllByRole("button")[0] as HTMLElement;
    first.focus();
    fireEvent.keyDown(list, { key: "ArrowRight" });
    const detail = screen.getByTestId("scene-detail");
    clean(detail);
    expect(within(detail).getAllByRole("listitem").length).toBeGreaterThanOrEqual(v.groups.length);
    fireEvent.keyDown(detail, { key: "ArrowLeft" });
    expect(screen.queryByTestId("scene-detail")).toBeNull();
    fireEvent.keyDown(screen.getByTestId("scene-options"), { key: "2" });
    expect(c.say).toHaveBeenCalledWith(v.options[1]);
  });

  it("a group the player does not know: '?' on the strip, never a number, and a range on every line", () => {
    const v = load("round-unknown");
    expect(v.groups.every((g) => g.lean === null && g.moved_points === null)).toBe(true);
    setup(v);
    const scene = screen.getByTestId("scene");
    clean(scene);
    for (const chip of screen.getAllByTestId("scene-chip")) {
      expect(chip.dataset.known).toBe("false");
      expect(chip.textContent).toContain("?");
      expect(chip.getAttribute("aria-label")).toContain("Not known how they lean");
      // How it moved is an arrow, never points.
      expect(chip.textContent).not.toMatch(/\d/);
    }
    // Every line with a change for a group it cannot read shows that change as a range.
    const ranged = v.options.filter((o) => o.stands.some((c) => !c.exact));
    expect(ranged.length).toBeGreaterThan(0);
    const rows = screen.getAllByTestId("scene-option");
    const i = v.options.indexOf(ranged[0] as (typeof v.options)[number]);
    fireEvent.click(within(rows[i] as HTMLElement).getByTestId("scene-more"));
    expect(screen.getByTestId("scene-detail").textContent).toMatch(/ to /);
    expect(screen.getByTestId("scene-detail").textContent).toContain("not known exactly");
  });

  it("asks before walking out", () => {
    const v = load("round");
    const c = setup(v);
    act(() => {
      fireEvent.keyDown(window, { key: "Escape" });
    });
    expect(screen.getByTestId("scene-leave")).toBeTruthy();
    fireEvent.click(screen.getByTestId("scene-walk-out"));
    expect(c.leave).toHaveBeenCalled();
  });

  it("shows the result: the outcome, a table of the groups, the paper, Why?", () => {
    const v = load("result");
    const c = setup(v);
    const result = screen.getByTestId("scene-result");
    clean(result);
    expect(within(result).getAllByRole("columnheader")).toHaveLength(4);
    expect(within(result).getAllByRole("row")).toHaveLength(v.groups.length + 1);
    expect(screen.getByTestId("scene-paper").textContent).not.toBe("");
    expect(within(result).getByTestId("why-button").dataset.event).toBe(String(v.result?.event));
    fireEvent.click(screen.getByTestId("scene-close"));
    expect(c.close).toHaveBeenCalled();
  });

  it("a negotiation shows what they want and what is on the table; a hearing, the count (EXCHANGE_SCENES §6.2, §6.3)", () => {
    const v = load("round");
    expect(screen.queryByTestId("scene-table")).toBeNull();
    const want = { key: "exchange-table-want-vote", args: { ...v.args, law_key: "policy-property-tax" } };
    const put = { key: "exchange-table-offer-vote", args: { ...v.args, law_key: "policy-property-tax" } };
    for (const plain of [false, true]) {
      setup({ ...v, layout: "table", table: { wants: [want], offered: [] }, count: null }, plain);
      let scene = screen.getByTestId("scene");
      expect(scene.dataset.layout).toBe("table");
      clean(scene);
      expect(screen.getByTestId("scene-table-theirs").textContent).toMatch(/Your vote for/);
      expect(screen.getByTestId("scene-table-yours").textContent).toMatch(/nothing yet/);
      expect(screen.queryByTestId("scene-count")).toBeNull();
      cleanup();
      setup({ ...v, layout: "table", table: { wants: [want], offered: [put] }, count: null }, plain);
      expect(screen.getByTestId("scene-table-yours").textContent).toMatch(/your vote for/);
      cleanup();
      setup({ ...v, layout: "members", table: null, count: { with: 2, against: 1, unknown: 1, needs: 3, of: 5 } }, plain);
      scene = screen.getByTestId("scene");
      clean(scene);
      expect(screen.getByTestId("scene-count").textContent).toBe("2 with you, 1 against, 1 you cannot read. You need 3 of 5.");
      expect(screen.queryByTestId("scene-table")).toBeNull();
      cleanup();
    }
    setup({ ...v, layout: "members", table: null, count: { with: 3, against: 0, unknown: 0, needs: 3, of: 5 } });
    expect(screen.getByTestId("scene-count").textContent).toBe("3 with you, 0 against. You need 3 of 5.");
  });

  it("in quick mode, is the same choices as a plain list", () => {
    const v = load("round");
    setup(v, true);
    const scene = screen.getByTestId("scene");
    expect(scene.dataset.mode).toBe("plain");
    clean(scene);
    expect(screen.getAllByTestId("scene-option")).toHaveLength(v.options.length);
    expect(screen.getByTestId("scene-prompt").textContent).toContain(v.other?.name ?? "");
    // Tags are written out.
    expect(scene.textContent).toMatch(/Lands|Costs you|Barely moves|Not known how/);
  });

  it("an offer, a line turned back and a friend's word carry their matter; the others say their kind", () => {
    const v = load("round");
    const first = v.options[0];
    if (!first) throw new Error("no line on offer");
    const said = { key: "exchange-table-say-offer-next-1", args: {} };
    const label = { key: "exchange-label-offer", args: { ...v.args, on_table: "yes", offer_key: "exchange-table-offer-vote", law_key: "policy-property-tax" } };
    const second = { key: "exchange-label-second", args: { ...v.args, second: "Ana Reyes" } };
    const options = [
      { ...first, id: "offer:a", kind: "offer" as const, label, said },
      { ...first, id: "second:a", kind: "second" as const, label: second, said },
      { ...first, id: "pass", kind: "pass" as const },
    ];
    for (const plain of [false, true]) {
      setup({ ...v, options }, plain);
      const kinds = screen.getAllByTestId("scene-option").map((r) => r.querySelector(".scn-tag-kind")?.textContent ?? "");
      expect(kinds[0]).toMatch(/^Put it on the table: /);
      expect(kinds[1]).toBe("Let Ana Reyes speak for you");
      expect(kinds[2]).toBe("Move on");
      cleanup();
    }
  });

  it("in plain words too, a line that lands alike with the whole room says so once", () => {
    const v = load("round");
    expect(v.groups.length).toBeGreaterThan(1);
    const alike = v.groups.map((g) => ({ group: g.key, lo: -3, hi: -3, lo_steps: -1, hi_steps: -1, exact: true }));
    setup({ ...v, options: v.options.map((o) => ({ ...o, tags: alike })) }, true);
    for (const row of screen.getAllByTestId("scene-option")) {
      expect([...row.querySelectorAll(".scn-tag")].filter((t) => t.textContent === "Costs you a little with everyone")).toHaveLength(1);
      expect(row.textContent).not.toMatch(/Costs you a little with (?!everyone)/);
    }
  });

  describe("the plain list follows the device's Settings", () => {
    afterEach(() => {
      useGame.setState({ quickMode: false });
      useSettings.setState({ motion: "system" });
    });

    it("opens as the plain list in quick mode or with reduced motion, staged otherwise", () => {
      const v = load("round");
      useGame.setState({ quickMode: false });
      useSettings.setState({ motion: "full" });
      setup(v, "settings");
      expect(screen.getByTestId("scene").dataset.mode).toBe("stage");
      act(() => useGame.setState({ quickMode: true }));
      expect(screen.getByTestId("scene").dataset.mode).toBe("plain");
      act(() => {
        useGame.setState({ quickMode: false });
        useSettings.setState({ motion: "reduce" });
      });
      expect(screen.getByTestId("scene").dataset.mode).toBe("plain");
    });

    it("the scene's own switch overrides the Settings for that scene only", () => {
      const v = load("round");
      useSettings.setState({ motion: "reduce" });
      setup(v, "settings");
      const scene = screen.getByTestId("scene");
      expect(scene.dataset.mode).toBe("plain");
      fireEvent.click(screen.getByTestId("scene-plain-toggle"));
      expect(screen.getByTestId("scene").dataset.mode).toBe("stage");
      expect(useScene.getState().plainFor).toEqual({ [sceneKey(v)]: false });
      // Another scene still follows the Settings.
      act(() => useScene.setState({ open: { arc: v.arc + 1, beat: v.beat } }));
      expect(screen.getByTestId("scene").dataset.mode).toBe("plain");
    });
  });
});
