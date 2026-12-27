/// <reference types="node" />
// Playtest fixes 1 (the iPhone playtest): the countdowns' "this turn"
// (bug 1), a settled ask's status said once and the copy errors (bug 7),
// against the English locale and the engine's ask fixture.
import { fireEvent, render, screen } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { AskView } from "../engine/protocol/AskView";
import type { DecisionView } from "../engine/protocol/DecisionView";
import type { PocketView } from "../engine/protocol/PocketView";
import type { TermReviewView } from "../engine/protocol/TermReviewView";
import { englishTranslator } from "../i18n/englishLocale";
import { Translator } from "../i18n/fluent";
import { formatExpected } from "../i18n/format";
import { useGame } from "../state/gameStore";
import { TermReview } from "./act/TermReview";
import { AskRow } from "./asks/Asks";
import { roleText } from "./CharacterSheet";
import { deadlineText } from "./DecisionSheet";
import { valueText } from "./ParamSliders";
import { Pocket } from "./Pocket";

const fixture = JSON.parse(readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), "asks/asks.fixture.json"), "utf8")) as { pocket_asks: AskView[]; asks_recent: AskView[] };
const tr = englishTranslator();

describe("playtest fixes 1", () => {
  beforeEach(() => {
    useGame.setState({ tr, busy: false });
  });

  it("a deadline settled as this turn ends reads 'this turn', with no date before the bar's", () => {
    const d = { deadline: { day_number: 10, year: 2020, month: 1, day: 11 }, days_left: 0 } as DecisionView;
    expect(deadlineText(tr, d)).toBe("Decide this turn");
    expect(deadlineText(tr, { ...d, days_left: 9 })).toBe("Decide by January 11, 2020 · 9 days left");
    const offer = fixture.pocket_asks.find((a) => a.status === "offered");
    if (!offer) throw new Error("no offer in the fixture");
    render(
      <ul>
        <AskRow a={{ ...offer, days_left: 0 }} />
      </ul>,
    );
    const row = screen.getByTestId(`ask-${offer.id}`);
    expect(row.querySelector(".rw-when")?.textContent).toBe("This turn");
  });

  it("a settled ask says how it ended once, not under its title too", () => {
    const kept = fixture.asks_recent.find((a) => a.status === "kept");
    if (!kept) throw new Error("no settled ask in the fixture");
    render(
      <ul>
        <AskRow a={{ ...kept, status: "lapsed" }} />
      </ul>,
    );
    const text = screen.getByTestId(`ask-${kept.id}`).textContent ?? "";
    expect(text.split("Lapsed unanswered").length - 1).toBe(1);
  });

  it("copy: one point, a level of its range, a post by its holder's word, a whole expected count", () => {
    expect(tr.t("whip-why-ward", { lean: "left", dir: "up", points: 1 })).toBe("ward left (+1 point)");
    expect(tr.t("whip-why-ward", { lean: "left", dir: "down", points: 4 })).toBe("ward left (−4 points)");
    expect(`${tr.t("param-service-level")} ${valueText(tr, { unit_key: "unit-level", max: 5 }, "2")}`).toBe("Service level 2 of 5");
    expect(valueText(tr, { unit_key: "unit-homes-per-year", max: 900 }, "300")).toBe("300 homes / year");
    expect(tr.event("legacy-post_left", { post_key: "body-senate", role_key: "role-senator" })).toBe("Left office as Senator.");
    expect(formatExpected(15)).toBe("15");
    expect(formatExpected(6.63)).toBe("6.6");
    expect(tr.t("ui-whip", { yes: formatExpected(15), seats: 15, needed: 8 })).toBe("Expected yes 15 of 15 (needs 8)");
  });
});

// The simulated playthrough of 2026-12-26 (DEC-122).
describe("playtest fixes 2", () => {
  const fixtures = path.join(path.dirname(fileURLToPath(import.meta.url)), "fixtures");
  const pocket = JSON.parse(readFileSync(path.join(fixtures, "pocket/pocket.json"), "utf8")) as PocketView;
  const date = { day_number: 100, year: 2026, month: 5, day: 12 };
  const show = (p: Partial<PocketView>, more: object = {}) => {
    useGame.setState({ tr, busy: false, pocket: { ...pocket, ...p }, pocketOpen: true, pocketTab: "today", folds: {}, office: null, overview: null, ...more });
    render(<Pocket />);
  };

  it("a quiet turn offers to skip ahead, and says to what and when", () => {
    const openTermReview = vi.fn(() => Promise.resolve());
    show({ needs_you: [], skip: { target: "campaign", name_key: "skip-target-campaign", date, lapses: [] } }, { openTermReview });
    const b = screen.getByTestId("today-skip");
    expect(b.textContent).toMatch(/^Skip ahead to the campaign, May 12/);
    fireEvent.click(b);
    expect(openTermReview).toHaveBeenCalledWith(true);
  });

  it("a turn with something waiting does not", () => {
    show({ skip: null });
    expect(screen.queryByTestId("today-skip")).toBeNull();
  });

  it("the skip sheet opens on where to stop, and skips there", () => {
    const skip = vi.fn(() => Promise.resolve());
    const termReview = {
      directives: [],
      targets: [
        { target: "next_session", name_key: "skip-target-next_session", date, lapses: [] },
        { target: "election", name_key: "skip-target-election", date: { ...date, month: 11 }, lapses: [{ id: 4, title_key: "ask-town-hall-here", args: { asker_hood: "Hillvale" }, by: { ...date, month: 10 } }] },
      ],
      skipping: null,
      act_over: false,
    } satisfies TermReviewView;
    useGame.setState({ tr, busy: false, termReview, skip, skipProgress: null });
    render(<TermReview />);
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Skip ahead");
    // The nearest is chosen already.
    expect(screen.getByTestId<HTMLInputElement>("skip-target-next_session").checked).toBe(true);
    expect(screen.queryByTestId("skip-lapses")).toBeNull();
    fireEvent.click(screen.getByTestId("skip-target-election"));
    // A skip does not stop for a small ask, so the sheet says which run out on the way.
    expect(screen.getByTestId("skip-lapses").textContent).toMatch(/^Answer this first, or it runs out on the way:A meeting in Hillvale, by October \d+, \d{4}$/);
    fireEvent.click(screen.getByTestId("skip-go"));
    expect(skip).toHaveBeenCalledWith("election");
    expect(screen.getByTestId("term-review").textContent).not.toContain("⟦");
  });

  it("an event offers Go while it is on; before that it says how far off it is, and after, that it is over", () => {
    const at = pocket.fortnight[0];
    if (!at) throw new Error("no event in the fixture");
    const e = { ...at, today: true, here: false, attended: false, expected: false };
    show({
      fortnight: [
        { ...e, id: "on", now: true, starts_after: null },
        { ...e, id: "later", now: false, starts_after: 2 },
        { ...e, id: "past", now: false, starts_after: null },
      ],
    });
    expect(screen.getByTestId("cal-go-on")).toBeTruthy();
    expect(screen.queryByTestId("cal-go-later")).toBeNull();
    expect(screen.queryByTestId("cal-go-past")).toBeNull();
    const told = (id: string) => screen.getByTestId(`cal-${id}`).textContent ?? "";
    expect(told("later")).toMatch(/once you have done 2 more things today/);
    expect(told("past")).toMatch(/over/i);
  });

  it("names someone standing against the player as that, whatever their work", () => {
    expect(roleText(tr, { role_key: "occupation-editor", against: true })).toMatch(/ · running against you$/);
    expect(roleText(tr, { role_key: "occupation-editor" })).not.toMatch(/against/);
  });

  it("a law named in a line takes its own neighborhood, not the scene's", () => {
    const t = new Translator("en", "pol = Rent relief in { $hood }\nsay = In { $hood } I would say this: { $law } worked.\nsays = I passed { $law }.\n");
    expect(t.event("say", { hood: "Westfield", law_key: "pol", "law.hood": "Old Quay" })).toBe("In Westfield I would say this: Rent relief in Old Quay worked.");
    // With no name of its own it takes the scene's, as before.
    expect(t.event("says", { hood: "Westfield", law_key: "pol" })).toBe("I passed Rent relief in Westfield.");
  });
});
