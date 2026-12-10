// The draft as front pages (DEC-101 §3; STAGED_ARCS A8; the owner's queue of
// 2026-11-26) against the engine's own view (fixtures/draft/draft_3.json,
// written by crates/mandate-wasm/tests/draft.rs): each opening is its town's
// paper (masthead, date, the line as the headline, its standfirst, the people
// in the story, "Your seat" and a button to begin there); the papers are a
// list with dots; the screen names no score; while the audition runs the
// presses roll and sheets land as forks are played; choosing sends the
// opening's place in the draft. Names, ids and counts come from the fixture.
import { fireEvent, render, screen, within } from "@testing-library/react";
import { englishTranslator } from "../i18n/englishLocale";
import { formatDate } from "../i18n/format";
import { useGame } from "../state/gameStore";
import type { DraftView } from "../engine/protocol/DraftView";
import fixture from "../components/fixtures/draft/draft_3.json";
import { Draft, paperName, seatLine, tagWords } from "./Draft";

const draft = fixture as DraftView;
const tr = englishTranslator();

function setup(over: Partial<ReturnType<typeof useGame.getState>> = {}) {
  const chooseOpening = vi.fn(() => Promise.resolve());
  const rerollDraft = vi.fn(() => Promise.resolve());
  const leaveDraft = vi.fn();
  useGame.setState({ tr, busy: false, draft, draftProgress: null, draftSeed: "1", progress: null, chooseOpening, rerollDraft, leaveDraft, ...over });
  return { chooseOpening, rerollDraft, leaveDraft };
}

describe("the draft as front pages", () => {
  it("prints each opening as its town's paper, best first: masthead, date, headline, standfirst, the cast, the seat", () => {
    setup();
    render(<Draft />);
    const list = screen.getByRole("list", { name: tr.t("ui-papers") });
    const papers = within(list).getAllByTestId("draft-opening");
    expect(papers).toHaveLength(draft.openings.length);
    expect(draft.openings.length).toBe(3);
    draft.openings.forEach((o, i) => {
      // The day play begins: the draft's, or the race's own day when the paper is the challenger's.
      const date = formatDate(tr, o.opens);
      const p = papers[i] as HTMLElement;
      // The masthead: the town's own paper (the engine's outlet), the day play begins, the town.
      expect(within(p).getByTestId("paper-name").textContent).toBe(paperName(tr, o));
      expect(paperName(tr, o)).not.toMatch(/⟦|\{/);
      expect(p.textContent).toContain(date);
      expect(within(p).getByTestId("paper-town").textContent).toBe(o.town_name);
      // The line is the headline (the paper's heading names it), the standfirst under it; every argument filled.
      const head = within(p).getByRole("heading", { level: 2 });
      expect(head.textContent).toBe(tr.event(o.pitch_key ?? "", o.args));
      expect(screen.getAllByRole("listitem", { name: head.textContent ?? "" })).toContain(p);
      const stand = within(p).getByTestId("draft-standfirst").textContent ?? "";
      expect(stand).toBe(tr.event(o.standfirst_key ?? "", o.args));
      for (const t of [head.textContent ?? "", stand]) {
        expect(t.length).toBeGreaterThan(15);
        expect(t).not.toMatch(/\{|\}|\$|⟦/);
      }
      // The people in the story, by name and their own role word.
      const cast = within(p).getByRole("list", { name: tr.t("ui-paper-cast") });
      expect(o.cast.length).toBeGreaterThan(0);
      for (const c of o.cast) {
        expect(cast.textContent).toContain(c.name);
        expect(cast.textContent).toContain(tr.t(c.role_key));
      }
      // A still of the town's centre, named for a screen reader.
      expect(within(p).getByRole("img", { name: tr.t("ui-paper-photo", { town: o.town_name }) })).toBeTruthy();
      // The foot: the seat, and the button to begin there.
      expect(within(p).getByTestId("draft-seat").textContent).toBe(tr.t(o.stands ? "ui-paper-stands" : "ui-paper-seat", { seat: seatLine(tr, o) ?? "" }));
      for (const w of tagWords(tr, o)) expect(p.textContent).toContain(w);
      expect(within(p).getByRole("button", { name: `Begin in ${o.town_name}` })).toBeTruthy();
    });
  });

  it("names no score", () => {
    setup();
    const { container } = render(<Draft />);
    expect(container.textContent?.toLowerCase()).not.toMatch(/score|agency|escalation|visibility|pacing/);
    expect(JSON.stringify(draft)).not.toMatch(/score|agency|escalation|visibility|pacing|total/);
  });

  it("has a dot for each paper; a dot or an arrow key turns to that paper, and nothing turns on its own", () => {
    setup();
    render(<Draft />);
    const dots = within(screen.getByTestId("paper-dots")).getAllByRole("button");
    expect(dots).toHaveLength(draft.openings.length);
    draft.openings.forEach((o, i) => expect(dots[i]?.getAttribute("aria-label")).toBe(tr.t("ui-paper-dot", { n: i + 1, count: draft.openings.length, town: o.town_name })));
    expect(dots[0]?.getAttribute("aria-current")).toBe("true");
    fireEvent.click(dots[2] as HTMLElement);
    expect(dots[2]?.getAttribute("aria-current")).toBe("true");
    expect(dots[0]?.getAttribute("aria-current")).toBeNull();
    const list = screen.getByTestId("draft-list");
    fireEvent.keyDown(list, { key: "ArrowLeft" });
    expect(dots[1]?.getAttribute("aria-current")).toBe("true");
    fireEvent.keyDown(list, { key: "ArrowRight" });
    expect(dots[2]?.getAttribute("aria-current")).toBe("true");
  });

  it("prints two papers when the world drafts two", () => {
    setup({ draft: { ...draft, openings: draft.openings.slice(0, 2) } });
    render(<Draft />);
    expect(screen.getAllByTestId("draft-opening")).toHaveLength(2);
    expect(within(screen.getByTestId("paper-dots")).getAllByRole("button")).toHaveLength(2);
    expect(screen.getByText(tr.t("ui-draft-intro"))).toBeTruthy();
  });

  it("choosing sends the opening's place; surprise me takes the first; other openings rerolls; back leaves", () => {
    const { chooseOpening, rerollDraft, leaveDraft } = setup();
    render(<Draft />);
    const last = draft.openings.length - 1;
    fireEvent.click(within(screen.getAllByTestId("draft-opening")[last] as HTMLElement).getByTestId("draft-choose"));
    expect(chooseOpening).toHaveBeenLastCalledWith(last);
    fireEvent.click(screen.getByRole("button", { name: "Surprise me" }));
    expect(chooseOpening).toHaveBeenLastCalledWith(0);
    fireEvent.click(screen.getByRole("button", { name: "Other openings" }));
    expect(rerollDraft).toHaveBeenCalledTimes(1);
    fireEvent.click(screen.getByRole("button", { name: "Back" }));
    expect(leaveDraft).toHaveBeenCalledTimes(1);
  });

  it("the challenger's start is always there: under the papers, chosen outright, and not repeated when it is one of them", () => {
    const c = draft.challenger;
    if (!c) throw new Error("the fixture's world has no race to stand in");
    expect(c.stands).toBe(true);
    // The papers without the race (the fixture's world may draft it as one of them).
    const papers = draft.openings.filter((o) => !o.stands);
    const chooseChallenger = vi.fn(() => Promise.resolve());
    const { chooseOpening } = setup({ chooseChallenger, draft: { ...draft, openings: papers } });
    const { unmount } = render(<Draft />);
    const box = screen.getByTestId("draft-challenger");
    expect(within(box).getByTestId("draft-challenger-pitch").textContent).toBe(tr.event(c.pitch_key ?? "", c.args));
    expect(box.textContent).toContain(c.town_name);
    expect(box.textContent).toContain(formatDate(tr, c.opens));
    expect(box.textContent).not.toMatch(/\{|\}|\$|⟦/);
    fireEvent.click(within(box).getByRole("button", { name: `Run in ${c.town_name}` }));
    expect(chooseChallenger).toHaveBeenCalledTimes(1);
    expect(chooseOpening).not.toHaveBeenCalled();
    unmount();
    // Drafted as one of the three: its paper says what the player runs for, and the box under them is gone.
    setup({ chooseChallenger, draft: { ...draft, openings: [papers[0], c, papers[1]].filter((o) => o !== undefined) } });
    render(<Draft />);
    expect(screen.queryByTestId("draft-challenger")).toBeNull();
    const paper = screen.getAllByTestId("draft-opening")[1] as HTMLElement;
    expect(paper.dataset.stands).toBe("1");
    expect(within(paper).getByTestId("draft-seat").textContent).toBe(tr.t("ui-paper-stands", { seat: seatLine(tr, c) ?? "" }));
    expect(paper.textContent).toContain(formatDate(tr, c.opens));
  });

  it("while the world is made, the presses roll and no sheet has landed", () => {
    setup({ draft: null, draftProgress: null, progress: { stage: "progress-terrain", fraction: 0.4 } });
    render(<Draft />);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(tr.t("ui-press-rolling"));
    const status = screen.getByTestId("draft-progress");
    expect(status.textContent).toContain(tr.t("progress-terrain"));
    expect(within(screen.getByTestId("press-sheets")).getAllByRole("listitem", { hidden: true }).map((s) => s.dataset.landed)).toEqual(["0", "0", "0"]);
  });

  it("while the engine auditions, the sheets land one by one as its forks are played, and no opening shows", () => {
    const landed = (done: number, total: number) => {
      setup({ draft: null, draftProgress: { done, total, scanning: false, months: 0 } });
      const { unmount } = render(<Draft />);
      const status = screen.getByTestId("draft-progress");
      expect(status.textContent).toContain(tr.t("progress-draft"));
      const bar = within(status).getByRole("progressbar") as HTMLProgressElement;
      expect(bar.value).toBe(done);
      expect(bar.max).toBe(total);
      const n = within(screen.getByTestId("press-sheets"))
        .getAllByRole("listitem", { hidden: true })
        .filter((s) => s.dataset.landed === "1").length;
      expect(screen.queryByTestId("draft-opening")).toBeNull();
      expect(screen.queryByRole("button", { name: "Surprise me" })).toBeNull();
      unmount();
      return n;
    };
    const counts = [0, 4, 8, 12, 14].map((d) => landed(d, 14));
    expect(counts[0]).toBe(0);
    expect(counts[counts.length - 1]).toBe(3);
    // One at a time, never back.
    counts.slice(1).forEach((c, i) => expect(c - (counts[i] ?? 0)).toBeGreaterThanOrEqual(0));
    expect(new Set(counts).size).toBe(4);
  });

  it("while the engine reads the world ahead, the bar runs without a value and no sheet has landed", () => {
    setup({ draft: null, draftProgress: { done: 0, total: 0, scanning: true, months: 7 } });
    render(<Draft />);
    const status = screen.getByTestId("draft-progress");
    expect(status.textContent).toContain(tr.t("progress-draft"));
    expect(status.dataset.scanning).toBe("1");
    expect(status.dataset.months).toBe("7");
    // Indeterminate: no value attribute, so the browser animates it.
    expect(within(status).getByRole("progressbar").hasAttribute("value")).toBe(false);
    expect(within(screen.getByTestId("press-sheets")).getAllByRole("listitem", { hidden: true }).map((s) => s.dataset.landed)).toEqual(["0", "0", "0"]);
    expect(screen.queryByTestId("draft-opening")).toBeNull();
  });
});
