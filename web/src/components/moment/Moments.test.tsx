// The big moments on the conversation's screen (DEC-121): how a crisis ended
// and the first law, told by someone; election night counted before it is
// settled. The words and figures are the engine's: these check what is shown,
// in which order, and that nothing is given away early.
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import type { CampaignView } from "../../engine/protocol/CampaignView";
import type { MomentView } from "../../engine/protocol/MomentView";
import type { PersonRefView } from "../../engine/protocol/PersonRefView";
import type { PostDto } from "../../engine/protocol/PostDto";
import type { RecapView } from "../../engine/protocol/RecapView";
import type { ResultView } from "../../engine/protocol/ResultView";
import { englishFtl } from "../../i18n/englishLocale";
import { Translator } from "../../i18n/fluent";
import { useGame } from "../../state/gameStore";
import { ElectionNight } from "../CampaignCards";
import { MomentSheet } from "./MomentSheet";

// A constitution whose offices have other names (DEC-098).
const tr = new Translator("en", `${englishFtl()}\noffice-reeve = Reeve\nrole-reeve = Reeve\n`);
const person = (id: number, name: string, role_key = "role-councillor"): PersonRefView => ({ id, ambient_slot: null, name, role_key, tier: "named", level: "known", rumoured: false, can_talk: false, has_news: false, elder: false, against: false });

const toll: MomentView = {
  kind: "ending",
  title: { key: "arc-heatwave", args: { hood: "Kingsrow" } },
  text: { key: "arc-heatwave-toll", args: { heat_deaths: "19", hood: "Kingsrow", place: "Pellholm", nurse: "Ada Holt" } },
  person: person(7, "Ada Holt", "occupation-nurse"),
  line: { key: "moment-arc-heatwave-toll", args: { heat_deaths: "19" } },
  headline: null,
};
const law: MomentView = {
  kind: "law",
  title: { key: "moment-law-title", args: { policy_key: "policy-parks" } },
  text: { key: "moment-law-first", args: { policy_key: "policy-parks", place: "Pellholm", yes: "7", no: "0" } },
  person: null,
  line: null,
  headline: null,
};
const recap = (moments: MomentView[]) => ({ turn: 9, from: {}, to: {}, outlet: null, moments, items: [], changes: [], notable: true, nights: [9] }) as unknown as RecapView;

const clean = (el: HTMLElement) => {
  expect(el.textContent).not.toContain("⟦");
  expect(el.textContent).not.toMatch(/\b(moment|night|arc|ui)-[a-z]/);
};

beforeEach(() => useGame.setState({ tr, quickMode: false, momentsOpen: false, recapOpen: false, electionNight: false, recap: null, campaign: null }));
afterEach(() => cleanup());

describe("a night's moments", () => {
  it("the one who lived it tells it, then the next, then the recap opens", () => {
    useGame.setState({ recap: recap([toll, law]), momentsOpen: true });
    render(<MomentSheet />);
    const sheet = screen.getByTestId("moment");
    clean(sheet);
    expect(screen.getByTestId("moment-speaker").textContent).toBe("Ada Holt");
    expect(screen.getByTestId("moment-text").textContent).toContain("19");
    expect(screen.getByTestId("moment-bubble").textContent).toContain("nobody came to knock");
    const go = screen.getByTestId("moment-continue");
    expect(document.activeElement).toBe(go);
    // The first press shows the rest of what is said; the next goes on.
    fireEvent.click(go);
    expect(screen.getByTestId("moment").dataset.kind).toBe("ending");
    fireEvent.click(go);
    expect(screen.getByTestId("moment").dataset.kind).toBe("law");
    // Nobody to tell it: no name, no bubble, the facts all the same.
    expect(screen.queryByTestId("moment-speaker")).toBeNull();
    expect(screen.queryByTestId("moment-bubble")).toBeNull();
    expect(screen.getByTestId("moment-text").textContent).toContain("7");
    clean(screen.getByTestId("moment"));
    fireEvent.click(screen.getByTestId("moment-continue"));
    expect(screen.queryByTestId("moment")).toBeNull();
    expect(useGame.getState().recapOpen).toBe(true);
  });

  it("Escape leaves for the recap", () => {
    useGame.setState({ recap: recap([toll]), momentsOpen: true });
    render(<MomentSheet />);
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByTestId("moment")).toBeNull();
    expect(useGame.getState().recapOpen).toBe(true);
  });

  it("a night without one goes to its recap", () => {
    useGame.setState({ recap: recap([]), electionNight: true, recapAfterNight: true });
    act(() => useGame.getState().closeElectionNight());
    expect(useGame.getState()).toMatchObject({ momentsOpen: false, recapOpen: true });
    useGame.setState({ recap: recap([toll]), recapOpen: false, electionNight: true, recapAfterNight: true });
    act(() => useGame.getState().closeElectionNight());
    expect(useGame.getState()).toMatchObject({ momentsOpen: true, recapOpen: false });
  });
});

const at = { kind: "municipality" as const, tier: "local", id: 1, name: "Pellholm", name_key: "jurisdiction-municipality" };
const post: PostDto = { kind: "office", id: "reeve", at, constituency_number: null, label_key: "office-reeve", role_key: "role-reeve" };
const cand = (name: string, party: number, votes: number, share: number, me: boolean, won: boolean) => ({ name, party, votes, share, final_poll: null, is_player: me, is_winner: won, was_incumbent: false });
const result = (over: Partial<ResultView> = {}): ResultView => ({
  post,
  date: { day_number: 1, year: 2030, month: 4, day: 3 } as unknown as ResultView["date"],
  candidates: [cand("Ines Vale", 0, 5100, 0.51, true, true), cand("Bram Oduya", 1, 4900, 0.49, false, false)],
  turnout: 0.6,
  decomposition: [],
  player_ran: true,
  player_won: true,
  count: {
    rows: [
      { name: "Ines Vale", party: 0, is_player: true },
      { name: "Bram Oduya", party: 1, is_player: false },
    ],
    steps: [
      { counted: 30, votes: [1400, 1500], shares: [1400 / 2900, 1500 / 2900], status: { key: "night-count-behind", args: { votes: "100" } } },
      { counted: 70, votes: [3500, 3450], shares: [3500 / 6950, 3450 / 6950], status: { key: "night-count-ahead", args: { votes: "50" } } },
    ],
  },
  ...over,
});
const offBallot: ResultView = { ...result({ player_ran: false }) };
delete offBallot.count;
const night = (over: Partial<CampaignView> = {}) =>
  ({
    parties: [
      { id: 0, name: "Civic Union", short: "CU", colour: 0, stances: [] },
      { id: 1, name: "Green Left", short: "GL", colour: 1, stances: [] },
    ],
    results: [result()],
    races: [],
    nominations: [],
    last_election: { day_number: 1 },
    seat_outcome: { post, key: "ui-seat-held", winner: null },
    night: [
      { who: "opponent", person: person(3, "Bram Oduya"), line: { key: "night-concede-close", args: { votes: "200" } } },
      { who: "party", person: person(4, "Lena Marsh"), line: { key: "night-party-held", args: {} } },
    ],
    ...over,
  }) as unknown as CampaignView;

describe("election night, on the ballot", () => {
  it("counts first, and says who won only at the end of it", () => {
    useGame.setState({ campaign: night(), electionNight: true });
    render(<ElectionNight />);
    const stage = () => screen.getByTestId("night-stage");
    const next = () => fireEvent.click(screen.getByTestId("night-next"));
    expect(stage().dataset.phase).toBe("count");
    expect(stage().textContent).toContain("30%");
    expect(screen.getByTestId("night-status").textContent).toContain("behind by 100");
    expect(stage().textContent).not.toMatch(/You won|You lost|Congratulations/);
    expect(screen.queryByTestId("my-result")).toBeNull();
    const bars = () => within(screen.getByTestId("night-count")).getAllByRole("listitem");
    expect(bars()[0]?.textContent).toContain("Ines Vale (you)");
    next();
    expect(stage().textContent).toContain("70%");
    expect(screen.getByTestId("night-status").textContent).toContain("ahead by 50");
    expect(stage().textContent).not.toMatch(/You won|You lost/);
    next();
    // The result, and the one who lost says it to the player's face; the rows keep their order.
    expect(stage().dataset.phase).toBe("opponent");
    expect(screen.getByTestId("night-heading").textContent).toMatch(/You won/);
    expect(screen.getByTestId("night-plate").textContent).toBe("Bram Oduya");
    expect(screen.getByTestId("night-bubble").textContent).toContain("200 votes");
    expect(bars()[0]?.textContent).toContain("5,100");
    clean(stage());
    next(); // the rest of the line
    next();
    expect(stage().dataset.phase).toBe("party");
    expect(screen.getByTestId("night-plate").textContent).toBe("Lena Marsh");
    next();
    next();
    // Then the whole night, as before.
    expect(screen.queryByTestId("night-stage")).toBeNull();
    expect(screen.getByTestId("my-result")).toBeTruthy();
    fireEvent.click(screen.getAllByRole("button", { name: "Continue" }).at(-1) as HTMLElement);
    expect(screen.queryByTestId("election-night")).toBeNull();
  });

  it("can be skipped to the result, and Escape goes to the results, not past them", () => {
    useGame.setState({ campaign: night(), electionNight: true });
    render(<ElectionNight />);
    fireEvent.click(screen.getByTestId("night-skip"));
    expect(screen.getByTestId("night-stage").dataset.phase).toBe("opponent");
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByTestId("night-stage")).toBeNull();
    expect(screen.getByTestId("my-result")).toBeTruthy();
    expect(useGame.getState().electionNight).toBe(true);
  });

  it("off the ballot, or in quick mode, it is the list at once", () => {
    useGame.setState({ campaign: night({ results: [offBallot], night: [] }), electionNight: true });
    render(<ElectionNight />);
    expect(screen.queryByTestId("night-stage")).toBeNull();
    expect(screen.getByTestId("night-not-running")).toBeTruthy();
    cleanup();
    useGame.setState({ campaign: night(), electionNight: true, quickMode: true });
    render(<ElectionNight />);
    expect(screen.queryByTestId("night-stage")).toBeNull();
    expect(screen.getByTestId("my-result")).toBeTruthy();
  });
});
