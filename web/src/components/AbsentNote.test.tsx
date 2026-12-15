// "If you don't vote you should just be absent" (owner, 2026-12-15): the player's own row on the whip reads absent
// until they declare, the forecast says it counts them absent, and End turn notes a vote they will miss, with
// "Vote now". The engine decides all of it (`WhipView.settled`, `BillView.player_absent`, `PocketView.absent_votes`).
import { fireEvent, render, screen } from "@testing-library/react";
import { AbsentNote } from "./AbsentNote";
import { ForecastAbsent } from "./BillCard";
import { ChamberWhip } from "./Chamber";
import { useGame } from "../state/gameStore";
import { englishTranslator } from "../i18n/englishLocale";
import type { BillView } from "../engine/protocol/BillView";
import type { OfficeView } from "../engine/protocol/OfficeView";
import type { PocketView } from "../engine/protocol/PocketView";
import type { WhipView } from "../engine/protocol/WhipView";

function row(over: Partial<WhipView>): WhipView {
  return {
    politician: 2,
    name: "Pavel Rowe",
    party: null,
    ward_number: 2,
    lean: "lean_yes",
    yes_probability: 0.7,
    is_player: false,
    level: "known",
    character: 20,
    exchanges_left: 2,
    brings_others: false,
    reasons: [],
    ...over,
  } as WhipView;
}

function bill(over: Partial<BillView> = {}): BillView {
  return {
    id: 4,
    name_key: "policy-transit",
    name_args: {},
    status: "under_consideration",
    whip_exact: true,
    expected_yes: 0.7,
    seats: 3,
    needed: 2,
    pass_pct: 49,
    player_absent: true,
    counts: "cast",
    whip: [row({}), row({ politician: 1, name: "Dana Reyes", is_player: true, lean: "absent", yes_probability: 0, settled: "absent", character: 10 })],
    can_vote: true,
    my_vote: null,
    party_line: "free",
    party_line_reason: null,
    ward_lean: "split",
    ward_for_pct: 50,
    ward_against_pct: 50,
    ward_certainty: "rough",
    owe_sponsor: false,
    sponsor_name: "Pavel Rowe",
    ...over,
  } as unknown as BillView;
}

describe("absent until you vote", () => {
  beforeEach(() => {
    useGame.setState({ tr: englishTranslator(), busy: false });
  });

  it("reads the player's own row as absent, with no chance of a yes, and says the forecast counts them absent", () => {
    useGame.setState({ office: { bills: [bill()], bodies: [], decided: [] } as unknown as OfficeView });
    render(<ChamberWhip />);
    const mine = screen.getByTestId("whip-absent");
    expect(mine).toHaveTextContent("You · Absent until you vote");
    const rows = screen.getAllByTestId("whip-row");
    const me = rows.find((r) => r.contains(mine)) as HTMLElement;
    expect(me).toHaveTextContent("Absent");
    expect(me).not.toHaveTextContent("% yes");
    expect(screen.getByTestId("forecast-absent")).toHaveTextContent("Until you vote, you are counted absent: an absent member counts neither way.");
    expect(document.body).not.toHaveTextContent(/⟦|\{\s*\$/);
  });

  it("names the seats a whole-body rule needs, and says nothing once the player has voted", () => {
    const { rerender } = render(<ForecastAbsent bill={bill({ counts: "seats", needed: 3, seats: 4 })} />);
    expect(screen.getByTestId("forecast-absent")).toHaveTextContent("it needs 3 of all 4 seats, so an absent seat counts against it.");
    rerender(<ForecastAbsent bill={bill({ player_absent: false, my_vote: "yes" })} />);
    expect(screen.queryByTestId("forecast-absent")).toBeNull();
  });

  it("notes beside End turn a vote the player will miss, and Vote now goes where they vote", () => {
    const visit = vi.fn(() => Promise.resolve());
    const openPocket = vi.fn();
    const chamber = { type: "place", place: 7 };
    useGame.setState({
      visit,
      openPocket,
      pocket: {
        routes: [{ action: "vote", late_night: false, neighborhood: null, to: { location: chamber } }],
        absent_votes: [
          { policy: 4, title_key: "policy-transit", args: {}, stage_key: "stage-vote-council" },
          { policy: 5, title_key: "policy-parks", args: {}, stage_key: "stage-vote-council" },
        ],
      } as unknown as PocketView,
    });
    render(<AbsentNote />);
    expect(screen.getByTestId("absent-note")).toHaveTextContent("You'll be absent from the vote on Transit frequency and one other.");
    fireEvent.click(screen.getByTestId("absent-vote-now"));
    expect(visit).toHaveBeenCalledWith(chamber);
    expect(openPocket).not.toHaveBeenCalled();
  });

  it("is not there when no vote is due that the player would miss", () => {
    useGame.setState({ pocket: { routes: [], absent_votes: [] } as unknown as PocketView });
    render(<AbsentNote />);
    expect(screen.queryByTestId("absent-note")).toBeNull();
  });
});
