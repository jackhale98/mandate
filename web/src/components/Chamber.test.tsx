import { fireEvent, render, screen, within } from "@testing-library/react";
import { DecidedLately, YourVote } from "./Chamber";
import { useGame } from "../state/gameStore";
import { Translator } from "../i18n/fluent";
import { englishTranslator } from "../i18n/englishLocale";
import { useWhy } from "./why/whyStore";
import type { BillView } from "../engine/protocol/BillView";
import type { DateView } from "../engine/protocol/DateView";
import type { OfficeView } from "../engine/protocol/OfficeView";

// The engine's answer to "Why?" is not awaited here: the control only has to ask.
const request = vi.fn(() => new Promise(() => undefined));
vi.mock("../engine/client", async (original) => ({
  ...(await original<typeof import("../engine/client")>()),
  engine: () => ({ request }),
}));

const FTL = `
ui-your-vote = Your vote
ui-party-line-yes = Your party expects you to vote yes.
ui-party-line-no = Your party expects you to vote no.
ui-party-line-free = A free vote: your party has no line.
ui-ward-view = Your ward's view: { $lean }. { $for }% for, { $against }% against ({ $certainty }).
ward-lean-leans_for = leans for
ward-lean-strongly_against = strongly against
ward-certainty-rough = rough estimate
ward-certainty-exact = exact
party-reason-fits = It fits their stance on { $issue }.
party-reason-free-torn = Their stance on { $issue } and who proposed it pull in opposite directions.
party-issue-housing = housing
ui-vote-yes = Vote yes
ui-vote-no = Vote no
ui-vote-abstain = Abstain
ui-vote-help = Public and final.
`;

function bill(over: Partial<BillView>): BillView {
  return {
    id: 1,
    can_vote: true,
    my_vote: null,
    owe_sponsor: false,
    sponsor_name: "",
    party_line: "yes",
    party_line_reason: { key: "party-reason-fits", args: { issue: "party-issue-housing" } },
    ward_support: 0.2,
    ward_lean: "leans_for",
    ward_for_pct: 60,
    ward_against_pct: 40,
    ward_certainty: "rough",
    ...over,
  } as unknown as BillView;
}

describe("YourVote", () => {
  beforeEach(() => {
    useGame.setState({ tr: new Translator("en", FTL), busy: false });
  });

  it("states the party line with its reason, in words", () => {
    render(<YourVote bill={bill({})} />);
    expect(screen.getByTestId("party-line-reason")).toHaveTextContent("It fits their stance on housing.");
    expect(screen.getByTestId("your-vote")).toHaveTextContent("Your party expects you to vote yes.");
  });

  it("shows the ward as a lean word, shares and how sure the estimate is, never a net number", () => {
    render(<YourVote bill={bill({})} />);
    const ward = screen.getByTestId("ward-view");
    expect(ward).toHaveTextContent("Your ward's view: leans for. 60% for, 40% against (rough estimate).");
    expect(ward.textContent).not.toMatch(/\+20/);
  });

  it("shows exact figures at the highest knowledge, and a free vote's reason", () => {
    render(
      <YourVote
        bill={bill({
          party_line: "free",
          party_line_reason: { key: "party-reason-free-torn", args: { issue: "party-issue-housing" } },
          ward_lean: "strongly_against",
          ward_for_pct: 7,
          ward_against_pct: 93,
          ward_certainty: "exact",
        })}
      />,
    );
    expect(screen.getByTestId("ward-view")).toHaveTextContent("strongly against. 7% for, 93% against (exact).");
    expect(screen.getByTestId("party-line-reason")).toHaveTextContent("Their stance on housing and who proposed it pull in opposite directions.");
  });
});

describe("DecidedLately (M6 note 24)", () => {
  beforeEach(() => {
    useGame.setState({ tr: englishTranslator() });
    useWhy.setState({ open: null });
    request.mockClear();
  });
  const date = (day: number): DateView => ({ day_number: 737000 + day, year: 2031, month: 3, day });
  const law = (id: number, over: Partial<BillView> = {}) => ({ id, name_key: "policy-transit", status: "in_effect", ...over }) as unknown as BillView;

  it("lists each law decided lately with its vote, its day and a Why? on the vote", () => {
    useGame.setState({
      office: {
        bills: [law(7), law(9, { status: "ended", end_reason: "defeated" })],
        decided: [
          { bill: 9, outcome: "defeated", yes: 2, no: 5, date: date(12), event: 410 },
          { bill: 7, outcome: "enacted", yes: 5, no: 2, date: date(5), event: 388 },
        ],
      } as unknown as OfficeView,
    });
    render(<DecidedLately />);
    const rows = screen.getAllByTestId("decided-bill");
    expect(rows.map((r) => r.getAttribute("data-outcome"))).toEqual(["defeated", "enacted"]);
    expect(rows[1]).toHaveTextContent("Transit frequency · Passed 5–2");
    expect(rows[1]).toHaveTextContent("March 5, 2031");
    expect(rows[0]).toHaveTextContent("Transit frequency · Voted down 2–5");
    expect(screen.getByTestId("decided-lately")).not.toHaveTextContent(/⟦|decided-|\{\s*\$/);
    // The control asks the engine about the vote's event.
    const why = within(rows[1] as HTMLElement).getByTestId("why-button");
    expect(why).toHaveAttribute("data-event", "388");
    expect(why).toHaveAccessibleName("Why? (Transit frequency)");
    fireEvent.click(why);
    expect(request).toHaveBeenCalledWith({ kind: "query", payload: { type: "why", event: 388, depth: null } });
  });

  it("says so when nothing was decided in the year", () => {
    useGame.setState({ office: { bills: [] } as unknown as OfficeView });
    render(<DecidedLately />);
    expect(screen.getByTestId("decided-lately")).toHaveTextContent("No bill has been decided here in the past year.");
    expect(screen.queryByTestId("why-button")).toBeNull();
  });
});
