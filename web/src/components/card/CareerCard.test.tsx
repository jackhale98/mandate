// The career card (M6 note 23) against the engine's own views
// (fixtures/card/*.json, written by crates/mandate-wasm/tests/career_card.rs):
// a run stepped away from on the first turn, and one stepped away from in a
// campaign in the middle of a scene. The card shows every section with no
// unfilled argument, says unfinished, names the race walked away from; Copy
// puts the text block on the clipboard; Share falls back to saving the image
// and copying the text where the device cannot share; the step-away dialog
// asks once. An arc that told one of the town's crises names the crisis
// beside its ending (fixtures/card/crisis_ending.json; STAGED_ARCS A6).
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import type { CareerCardView } from "../../engine/protocol/CareerCardView";
import first from "../fixtures/card/first_turn.json";
import midRace from "../fixtures/card/mid_race.json";
import crisisEnding from "../fixtures/card/crisis_ending.json";
import withImpact from "../fixtures/card/with_impact.json";
import { CareerCard } from "./CareerCard";
import { StepAway } from "./StepAway";
import { cardText, impactLine, pct, points, signed } from "./cardText";
import * as share from "./share";

const firstTurn = first as CareerCardView;
const mid = midRace as CareerCardView;
const marked = withImpact as CareerCardView;
const crisis = crisisEnding as CareerCardView;
const tr = englishTranslator();

function setup(card: CareerCardView | null, over: Partial<ReturnType<typeof useGame.getState>> = {}) {
  useGame.setState({ tr, careerCard: card, cardLoading: false, progress: null, ...over });
}

/** Fluent leaves `{$x}` (or `⟦key⟧` for a missing key) where something is unfilled. */
const unfilled = /\{|\}|\$|⟦/;

describe("the career card", () => {
  afterEach(() => vi.restoreAllMocks());

  it("shows every section of a run stepped away from on the first turn, marked unfinished", () => {
    setup(firstTurn);
    render(<CareerCard />);
    const c = screen.getByTestId("career-card");
    expect(c.dataset.unfinished).toBe("true");
    expect(screen.getByTestId("card-unfinished").textContent).toBe("Unfinished");
    expect(within(c).getByRole("heading", { name: firstTurn.name })).toBeTruthy();
    expect(c.textContent).toContain(firstTurn.town);
    expect(c.textContent).toContain(tr.t(`ui-card-size-${firstTurn.world.size}`));
    // The opening, with its rating and the facts behind it.
    const r = firstTurn.opening.rating;
    expect(r).not.toBeNull();
    const rating = screen.getByTestId("card-opening-rating").textContent ?? "";
    expect(rating).toContain(pct(r?.win_pm ?? 0));
    for (const f of r?.facts ?? []) expect(rating).toContain(tr.t(f.key));
    expect(screen.getByTestId("card-ended").textContent).toContain("Stepped away");
    expect(screen.getByTestId("card-code").textContent).toBe(firstTurn.code);
    expect(screen.getByTestId("card-build").textContent).toContain(firstTurn.build);
    expect(c.textContent).not.toMatch(unfilled);
  });

  it("names the race walked away from, with its rating at the time, and the matter under way", () => {
    setup(mid);
    render(<CareerCard />);
    const walked = screen.getByTestId("card-races").querySelector('[data-outcome="walked_away"]');
    expect(walked?.textContent).toContain("walked away from");
    // In plain words (playtest 2026-12-15: "rated 100% (4 of 4 plays won)").
    expect(walked?.textContent).toMatch(/\d+ of \d+ trial runs from here were won \(\d+%\)/);
    expect(screen.getByTestId("card-arcs").textContent).toContain("still underway");
    expect(screen.getByTestId("career-card").textContent).not.toMatch(unfilled);
  });

  it("names what the player changed in the town, and nothing for a passive run", () => {
    // A homes programme the player brought in for one district (crates/mandate-wasm/tests/player_mark.rs).
    setup(marked);
    render(<CareerCard />);
    const homes = marked.impact.find((l) => l.kind === "homes");
    expect(homes).toBeTruthy();
    const list = screen.getByTestId("card-impact");
    const line = list.querySelector('[data-kind="homes"]')?.textContent ?? "";
    expect(line).toContain(`homes started in ${homes?.change.args.district ?? "?"}.`);
    expect(line).toContain("You brought it in: Affordable housing program.");
    expect(list.textContent).not.toMatch(unfilled);
    expect(cardText(tr, marked)).toContain(line);
  });

  // 2026-12-17: a law's promise beside what it has done, in the card's own figures and the game's money format.
  it("says what a law promised beside what it did", () => {
    const line = (promise: { key: string; args: Record<string, string> }) =>
      impactLine(tr, {
        kind: "law",
        change: { key: "mark-law", args: { policy_key: "policy-hardship-fund", desc_key: "policy-hardship-fund-desc", town: "Iverland" } },
        cause: { key: "mark-by-sponsored-it", args: {} },
        law: 3,
        arc: null,
        hood: null,
        count: 0,
        on: { day_number: 0, year: 2020, month: 1, day: 1 },
        promise,
      });
    expect(line({ key: "promise-paid", args: { by_key: "promise-by-y1", months: "7", class: "low", then_money: "620", now_money: "1240", paid: "some" } })).toMatch(
      / Pays 620 a year to each adult on a low income when fully funded; about 1,240 paid to each so far\.$/,
    );
    expect(line({ key: "promise-target-homes-started", args: { by_key: "promise-by-y1", months: "1", form: "exact", then: "210", now: "4" } })).toMatch(
      / Promised 210 homes started within a year of passing \(it has been a month\); 4 started so far\.$/,
    );
    expect(line({ key: "promise-homes", args: { by_key: "promise-by-y3", months: "26", form: "range", direction: "up", lo: "40", hi: "120", now: "17", now_direction: "up" } })).toMatch(
      / Promised 40 to 120 more homes finished within three years of passing \(it has been 26 months\); 17 so far \(estimate\)\.$/,
    );
  });

  it("names the crisis an arc told beside how it ended, and only there", () => {
    setup(crisis);
    render(<CareerCard />);
    const told = crisis.arcs.filter((a) => a.crisis && !a.under_way);
    expect(told.length).toBeGreaterThan(0);
    const items = screen.getByTestId("card-arcs").querySelectorAll("li");
    crisis.arcs.forEach((a, i) => {
      const li = items[i];
      expect(li?.dataset.crisis).toBe(a.crisis ? "true" : undefined);
      if (!a.crisis) return;
      const name = tr.event(a.crisis.key, a.crisis.args);
      const ending = tr.event(a.text.key, a.text.args);
      expect(li?.textContent?.startsWith(`${name}: `)).toBe(true);
      expect(li?.textContent).toContain(ending);
    });
    expect(screen.getByTestId("card-arcs").textContent).not.toMatch(unfilled);
    const first = told[0];
    if (first?.crisis) expect(cardText(tr, crisis)).toContain(tr.event(first.crisis.key, first.crisis.args));
  });

  it("says nothing changed because of a player who did nothing", () => {
    setup(firstTurn);
    render(<CareerCard />);
    expect(firstTurn.impact).toEqual([]);
    expect(screen.getByTestId("card-impact-none").textContent).toBe("Nothing in the town changed because of you.");
  });

  it("the text block holds the same facts, short, with the code and the build", () => {
    for (const c of [firstTurn, mid]) {
      const text = cardText(tr, c);
      expect(text.split("\n")[0]).toBe("Mandate career card (unfinished)");
      expect(text).toContain(c.name);
      expect(text).toContain(c.code ?? "");
      expect(text).toContain(c.build);
      expect(text).not.toMatch(unfilled);
      expect(text.split("\n").length).toBeLessThan(24);
    }
    expect(cardText(tr, mid)).toContain("walked away from");
  });

  it("formats the engine's thousandths without computing anything", () => {
    expect(pct(750)).toBe("75%");
    expect(signed(250)).toBe("+0.25");
    expect(signed(-1500)).toBe("−1.50");
    expect(signed(0)).toBe("0.00");
    expect(points(122)).toBe("+12");
    expect(points(-131)).toBe("−13");
  });

  it("Copy puts the text block on the clipboard", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
    setup(firstTurn);
    render(<CareerCard />);
    fireEvent.click(screen.getByTestId("card-copy"));
    await waitFor(() => expect(screen.getByTestId("card-status").textContent).toBe("Copied."));
    expect(writeText).toHaveBeenCalledWith(cardText(tr, firstTurn));
  });

  it("Share without a share sheet saves the image and copies the text", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
    Object.defineProperty(navigator, "share", { value: undefined, configurable: true });
    Object.defineProperty(URL, "createObjectURL", { value: vi.fn(() => "blob:card"), configurable: true });
    Object.defineProperty(URL, "revokeObjectURL", { value: vi.fn(), configurable: true });
    const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
    const r = await share.shareCard("the text", "title", () => Promise.resolve(new Blob(["png"], { type: "image/png" })));
    expect(r).toBe("saved");
    expect(click).toHaveBeenCalledTimes(1);
    expect(writeText).toHaveBeenCalledWith("the text");
  });

  it("Share with a share sheet sends the image and the text", async () => {
    const shareFn = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "share", { value: shareFn, configurable: true });
    Object.defineProperty(navigator, "canShare", { value: () => true, configurable: true });
    const r = await share.shareCard("the text", "title", () => Promise.resolve(new Blob(["png"], { type: "image/png" })));
    expect(r).toBe("shared");
    const arg = (shareFn.mock.calls[0] as unknown as [ShareData])[0];
    expect(arg.text).toBe("the text");
    expect(arg.files?.[0]?.name).toBe(share.CARD_FILE);
    Object.defineProperty(navigator, "share", { value: undefined, configurable: true });
    Object.defineProperty(navigator, "canShare", { value: undefined, configurable: true });
  });

  it("while the engine makes the card, shows its progress", () => {
    setup(null, { cardLoading: true, progress: { stage: "progress-card", fraction: 0.4 } });
    render(<CareerCard />);
    expect(screen.getByTestId("card-loading").textContent).toContain("Measuring how your career began");
  });
});

describe("stepping away", () => {
  it("asks once, and stepping away sends the command", async () => {
    const stepAway = vi.fn(() => Promise.resolve());
    const openStepAway = vi.fn((open: boolean) => useGame.setState({ stepAwayOpen: open }));
    useGame.setState({ tr, stepAwayOpen: true, busy: false, campaign: null, stepAway, openStepAway });
    render(<StepAway />);
    const d = screen.getByTestId("step-away-dialog");
    expect(d.textContent).toContain("Step away from politics?");
    expect(d.textContent).toContain("unfinished");
    fireEvent.click(screen.getByTestId("step-away-yes"));
    expect(stepAway).toHaveBeenCalledTimes(1);
    act(() => {
      fireEvent.click(screen.getByTestId("step-away-no"));
    });
    expect(openStepAway).toHaveBeenLastCalledWith(false);
  });
});
