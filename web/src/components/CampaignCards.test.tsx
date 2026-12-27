import { fireEvent, render, screen, within } from "@testing-library/react";
import { Calendar, ElectionNight, RaceCard, RaceStanding } from "./CampaignCards";
import { postTitle, signerText } from "./posts";
import { useGame } from "../state/gameStore";
import { Translator } from "../i18n/fluent";
import { englishFtl } from "../i18n/englishLocale";
import type { CampaignView } from "../engine/protocol/CampaignView";
import type { NominationView } from "../engine/protocol/NominationView";
import type { PostDto } from "../engine/protocol/PostDto";

// A constitution whose local posts have other names (DEC-098): every label
// comes from the posts the engine sends, so the cards follow it.
const tr = new Translator("en", `${englishFtl()}\nbody-moot = Town moot\noffice-reeve = Reeve\nrole-alderman = Alderman\nrole-reeve = Reeve\n`);
const at = { kind: "municipality" as const, tier: "local", id: 1, name: "Ashford", name_key: "jurisdiction-municipality" };
const seat: PostDto = { kind: "seat", id: "moot", at, constituency_number: 3, label_key: "body-moot", role_key: "role-alderman" };
const office: PostDto = { kind: "office", id: "reeve", at, constituency_number: null, label_key: "office-reeve", role_key: "role-reeve" };
const nomination = (post: PostDto, over: Partial<NominationView> = {}): NominationView => ({
  post,
  held: false,
  open: true,
  reason_key: null,
  min_standing: null,
  chosen: false,
  holder: null,
  holder_party: null,
  holder_same_party: false,
  holder_outlook_key: null,
  gate_standing: null,
  standing: 55,
  warning_key: null,
  primary: null,
  ...over,
});
const parties = [
  { id: 0, name: "Civic Union", short: "CU", colour: 0, stances: [] },
  { id: 1, name: "Green Left", short: "GL", colour: 1, stances: [] },
];

function campaign(over: Partial<CampaignView> = {}): CampaignView {
  return {
    election_day: null,
    campaign_opens: null,
    days_to_election: null,
    in_campaign: false,
    filing: null,
    nominations: [nomination(seat, { held: true, chosen: true }), nomination(office)],
    player_in_office: true,
    player_party: null,
    parties: [],
    races: [],
    results: [],
    last_election: null,
    seat_outcome: null,
    night: [],
    refusal: null,
    ...over,
  };
}

function setup() {
  const perform = vi.fn(async () => null);
  useGame.setState({ tr, busy: false, perform });
  return perform;
}

describe("filing and races follow the constitution's posts", () => {
  it("offers each post the engine lists, then standing down, and files for the post itself", () => {
    const perform = setup();
    render(<Calendar c={campaign()} />);
    const radios = within(screen.getByTestId("election-calendar")).getAllByRole("radio");
    expect(radios.map((r) => r.parentElement?.textContent)).toEqual(["Run again: Ward 3", "Run for Reeve", "Step down"]);
    expect((radios[0] as HTMLInputElement).checked).toBe(true);
    fireEvent.click(screen.getByLabelText("Run for Reeve"));
    expect(perform).toHaveBeenCalledWith({ type: "file", post: office, retire: false });
    fireEvent.click(screen.getByLabelText("Step down"));
    expect(perform).toHaveBeenLastCalledWith({ type: "file", post: null, retire: true });
  });

  it("closes a post the party will not back, and says why in the post's own words", () => {
    setup();
    render(<Calendar c={campaign({ nominations: [nomination(seat, { held: true, chosen: true }), nomination(office, { open: false, reason_key: "ui-nomination-standing", min_standing: 40 })] })} />);
    expect((screen.getByLabelText("Run for Reeve") as HTMLInputElement).disabled).toBe(true);
    expect(screen.getByText("Your party will only back you for Reeve with Standing of 40 or more.")).toBeTruthy();
  });

  it("names the holder, the party's rule for its own holder and the gate before filing", () => {
    setup();
    const held = nomination(office, {
      holder: "Ann Kerr",
      holder_party: 0,
      holder_same_party: true,
      holder_outlook_key: "ui-holder-usually-stands",
      gate_standing: 40,
      standing: 55.4,
      warning_key: "ui-nomination-warn-seat",
    });
    render(<Calendar c={campaign({ parties, player_party: 0, nominations: [nomination(seat, { held: true, chosen: true }), held] })} />);
    const notes = screen.getByTestId("nomination-notes");
    expect(notes.textContent).toContain("Held by Ann Kerr");
    expect(notes.textContent).toContain("Civic Union");
    expect(notes.textContent).toContain("usually runs again");
    expect(notes.textContent).not.toMatch(/%/);
    expect(within(notes).getByText("Your party backs its own holder when they run again.")).toBeTruthy();
    expect(within(notes).getByText("If Ann Kerr runs again, the party nominates them and you run for your seat instead.")).toBeTruthy();
    expect(within(notes).getByText("Your party asks Standing of 40 for this. Yours is 55.")).toBeTruthy();
  });

  it("offers a challenge to the party's own holder with the engine's odds, method and cost (owner, 2026-12-16)", () => {
    const perform = setup();
    const held = nomination(office, {
      holder: "Ann Kerr",
      holder_party: 0,
      holder_same_party: true,
      holder_outlook_key: "ui-holder-usually-stands",
      gate_standing: 40,
      warning_key: "ui-nomination-warn-primary-seat",
      primary: { method_key: "primary-method-party_members", odds: 0.374, part_keys: ["primary-part-record-up", "primary-part-standing-down"], loss_standing: 10 },
    });
    render(<Calendar c={campaign({ parties, player_party: 0, nominations: [nomination(seat, { held: true, chosen: true }), held] })} />);
    const p = screen.getByTestId("primary");
    expect(p.textContent).toContain("Decided by a vote of your party's members the day the campaign opens.");
    expect(within(p).getByTestId("primary-odds").textContent).toBe("Your chance against Ann Kerr today: 37%");
    expect(p.textContent).toContain("Your record of work is stronger than theirs.");
    expect(p.textContent).toContain("Your Standing with your party is low.");
    expect(p.textContent).toContain("Losing costs you 10 Standing with your party.");
    // The party's rule for its own holder gives way to the challenge.
    expect(screen.queryByText("Your party backs its own holder when they run again.")).toBeNull();
    expect(screen.getByText("If Ann Kerr runs again, you face them for your party's nomination. Lose, and you run for your seat instead.")).toBeTruthy();
    fireEvent.click(screen.getByLabelText("Challenge for Reeve"));
    expect(perform).toHaveBeenCalledWith({ type: "file", post: office, retire: false });
  });

  it("tells a lost primary once the campaign opens", () => {
    setup();
    const refusal = {
      key: "nomination-refused",
      args: { why_key: "nomination-why-primary", then_key: "nomination-then-seat", holder: "Ann Kerr", post_key: "office-reeve", district_key: "ui-post-seat", tier: "local", n: "3", standing: "45", min: "40" },
    };
    render(<Calendar c={campaign({ in_campaign: true, refusal })} />);
    expect(screen.getByTestId("nomination-refused").textContent).toBe("Ann Kerr beat you for your party's nomination for Reeve. You are running for your seat in Ward 3.");
  });

  it("says an open post is open, and shows the party's refusal once the campaign opens", () => {
    setup();
    const refusal = {
      key: "nomination-refused",
      args: { why_key: "nomination-why-holder", then_key: "nomination-then-seat", holder: "Ann Kerr", post_key: "office-reeve", district_key: "ui-post-seat", tier: "local", n: "3", standing: "55", min: "40" },
    };
    render(<Calendar c={campaign({ in_campaign: true, refusal })} />);
    expect(screen.getByTestId("nomination-notes").textContent).toContain("Nobody holds it now.");
    expect(screen.getByTestId("nomination-refused").textContent).toBe("Your party has nominated Ann Kerr again for Reeve. You are running for your seat in Ward 3.");
  });

  it("shows election night when the player was on no ballot: the races, who won, and their seat", () => {
    setup();
    const date = { day_number: 100, year: 2031, month: 11, day: 4 };
    const result = (post: PostDto, winner: string, party: number) => ({
      post,
      date,
      candidates: [
        { name: winner, party, votes: 900, share: 0.6, final_poll: null, is_player: false, is_winner: true, was_incumbent: false },
        { name: "Bo Lind", party: 1 - party, votes: 600, share: 0.4, final_poll: null, is_player: false, is_winner: false, was_incumbent: true },
      ],
      turnout: 0.5,
      decomposition: [],
      player_ran: false,
      player_won: false,
    });
    useGame.setState({
      electionNight: true,
      campaign: campaign({
        parties,
        last_election: date,
        results: [result(office, "Ann Kerr", 0), result(seat, "Cy Moss", 1)],
        seat_outcome: { post: seat, key: "ui-seat-passed", winner: "Cy Moss" },
      }),
    });
    render(<ElectionNight />);
    expect(screen.getByTestId("night-not-running").textContent).toBe("You were not on the ballot.");
    expect(screen.getByTestId("night-seat").textContent).toBe("Cy Moss now holds Ward 3, the post you held.");
    expect(screen.getByRole("heading", { name: "Reeve" })).toBeTruthy();
    expect(screen.getByTestId("night-seats").textContent).toContain("won by Cy Moss");
  });

  it("titles a race by its post", () => {
    setup();
    const race = { post: office, is_player_race: true, candidates: [], polls: [], poll_average: null, player_awareness: null };
    render(<RaceCard race={race} c={campaign()} />);
    expect(screen.getByRole("heading", { name: "Reeve" })).toBeTruthy();
    expect(postTitle(tr, seat)).toBe("Ward 3");
    expect(postTitle(tr, { ...seat, at: { ...at, tier: "national" } })).toBe("District 3");
  });

  it("names the signer by the office's label", () => {
    expect(signerText(tr, { office, lean: "lean_veto" })).toBe("Reeve: leaning to veto");
  });
});

describe("the race as the polls stand (playtest of 2026-12-15)", () => {
  it("shows the player against each named opponent, the lead and the polls it reads", () => {
    setup();
    useGame.setState({
      campaign: campaign({
        in_campaign: true,
        parties,
        standing: {
          post: seat,
          rows: [
            { politician: 1, name: "Ada Brook", party: 0, is_player: true, is_incumbent: true, share: 0.44, change: -3 },
            { politician: 2, name: "Hal Moss", party: 1, is_player: false, is_incumbent: false, share: 0.51, change: 2 },
          ],
          polled: { day_number: 10, year: 2031, month: 3, day: 5 },
          polls: 2,
          lead: -7,
          status_key: "race-standing-behind",
        },
      }),
    });
    render(<RaceStanding />);
    const card = screen.getByTestId("race-standing");
    expect(card).toHaveTextContent("You trail by 7 points in the polls.");
    const rows = within(card).getAllByTestId("race-standing-row");
    expect(rows[0]).toHaveAttribute("data-player", "1");
    expect(rows[0]).toHaveTextContent("Ada Brook (you)");
    expect(rows[0]).toHaveTextContent("44%");
    expect(rows[1]).toHaveTextContent("Hal Moss");
    expect(rows[1]).toHaveTextContent("+2 since the last poll");
    expect(card).not.toHaveTextContent(/⟦|\{\s*\$/);
  });

  it("shows nothing when the player is on no ballot", () => {
    setup();
    useGame.setState({ campaign: campaign() });
    const { container } = render(<RaceStanding />);
    expect(container).toBeEmptyDOMElement();
  });
});
