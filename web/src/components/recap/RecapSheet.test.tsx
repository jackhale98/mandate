import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { RecapSheet, RECAP_SHOWN, grouped } from "./RecapSheet";
import { useGame } from "../../state/gameStore";
import { englishTranslator } from "../../i18n/englishLocale";
import type { DateView } from "../../engine/protocol/DateView";
import type { RecapView } from "../../engine/protocol/RecapView";
import type { RecapItemView } from "../../engine/protocol/RecapItemView";

const request = vi.fn(() => new Promise(() => undefined));
vi.mock("../../engine/client", async (original) => ({
  ...(await original<typeof import("../../engine/client")>()),
  engine: () => ({ request }),
}));

const date = (day: number): DateView => ({ day_number: 737000 + day, year: 2031, month: 3, day }) as DateView;

const ask = (n: number): RecapItemView => ({
  group: "ask",
  text: { key: "recap-ask-lapsed", args: { ask: `ask ${n}` } },
  why: [],
  to: { type: "person", character: 40 + n },
});

function busy(): RecapView {
  return {
    turn: 3,
    from: date(7),
    to: date(14),
    outlet: { id: 1, name_key: "outlet-town-paper", place: "Ashford", kind: "town", credibility: "medium" },
    notable: true,
    nights: [1, 2, 3],
    items: [
      {
        group: "vote",
        text: { key: "recap-vote-passed", args: { stage: "First vote", policy: "Bus lanes", yes: "5", no: "2" } },
        why: [{ key: "recap-how-whip", args: {} }],
        vote: {
          policy: 9,
          stage_key: "stage-vote-b1",
          passed: true,
          veto: false,
          yes: 5,
          no: 2,
          needed: 4,
          blocs: [
            { party: 1, name: "Forward Coalition", short: "FC", colour: 0, line: "yes", yes: 3, no: 0 },
            { party: null, name: "", short: "", colour: null, line: "free", yes: 2, no: 2 },
          ],
          crossed: [{ character: 12, name: "Ada Brook", party: "FC", voted_yes: false }],
          my_vote: "yes",
          sponsor_is_player: true,
          lobbied: 0,
          how: "whip",
        },
        to: { type: "bill", policy: 9 },
      },
      { group: "town", text: { key: "recap-worry-first", args: { place: "Ashford", now: "rents" } }, why: [], to: { type: "place", location: { type: "street", neighborhood: 2 } } },
      ask(1),
      ask(2),
      ask(3),
      ask(4),
      ask(5),
      ask(6),
    ],
    changes: [
      { figure: "approval", label_key: "recap-figure-approval", scale_key: "recap-scale-approval", before: 10, after: 14, reasons: [{ key: "recap-why-press-kind", args: { n: "1" } }] },
      { figure: "record", label_key: "recap-figure-record", scale_key: "recap-scale-record", before: 30, after: 30, reasons: [] },
    ],
  } as unknown as RecapView;
}

describe("the night's recap (M6 'While you were away')", () => {
  const openCharacter = vi.fn(() => Promise.resolve());
  const visit = vi.fn(() => Promise.resolve());
  const openRecap = vi.fn(() => Promise.resolve());
  beforeEach(() => {
    openCharacter.mockClear();
    visit.mockClear();
    openRecap.mockClear();
    useGame.setState({ tr: englishTranslator(), recap: busy(), recapOpen: true, pocket: null, openCharacter, visit, openRecap });
  });

  it("groups the engine's items in its order and keeps the first few", () => {
    render(<RecapSheet />);
    const sheet = screen.getByTestId("recap");
    expect(within(sheet).getByText("While you were away")).toBeInTheDocument();
    expect(within(sheet).getAllByTestId("recap-item")).toHaveLength(RECAP_SHOWN);
    expect(within(sheet).getAllByRole("heading", { level: 3 }).map((h) => h.textContent)).toEqual(["Votes", "In town", "Asks", "Your standing"]);
    fireEvent.click(within(sheet).getByTestId("recap-more"));
    expect(within(sheet).getAllByTestId("recap-item")).toHaveLength(8);
  });

  it("names the vote's count by party, who crossed and how it was decided", () => {
    render(<RecapSheet />);
    const vote = screen.getByTestId("recap-vote");
    expect(vote).toHaveAttribute("data-how", "whip");
    expect(vote.textContent).toContain("5 to 2");
    expect(vote.textContent).toContain("4 needed");
    expect(within(vote).getByTestId("recap-blocs").textContent).toContain("FC");
    expect(within(vote).getByTestId("recap-blocs").textContent).toContain("No party");
    expect(within(vote).getByTestId("recap-crossed").textContent).toContain("Ada Brook");
    expect(screen.getByText("The parties held their lines, and the lines decided it.")).toBeInTheDocument();
  });

  it("shows only the figures that moved, with their reasons", () => {
    render(<RecapSheet />);
    const changes = within(screen.getByTestId("recap-changes")).getAllByTestId("recap-change");
    expect(changes.map((c) => c.getAttribute("data-figure"))).toEqual(["approval"]);
    expect(changes[0]?.textContent).toContain("A sympathetic story ran about you.");
    // One labeled scale per figure, approval signed (playtest of 2026-12-15: mixed scales).
    expect(changes[0]?.textContent).toContain("+10 → +14");
    expect(changes[0]?.textContent).toContain("(net points, −100 to 100)");
  });

  it("goes to the person or walks to the place an item names", () => {
    render(<RecapSheet />);
    const links = screen.getAllByTestId("recap-go");
    fireEvent.click(links.find((l) => l.getAttribute("data-to") === "place") as HTMLElement);
    expect(visit).toHaveBeenCalledWith({ type: "street", neighborhood: 2 });
    expect(useGame.getState().recapOpen).toBe(false);
    act(() => useGame.setState({ recapOpen: true }));
    fireEvent.click(screen.getAllByTestId("recap-go").find((l) => l.getAttribute("data-to") === "person") as HTMLElement);
    expect(openCharacter).toHaveBeenCalledWith(41);
  });

  it("offers the earlier nights it keeps", () => {
    render(<RecapSheet />);
    fireEvent.click(screen.getByTestId("recap-night-2"));
    expect(openRecap).toHaveBeenCalledWith(2);
  });

  it("says so when the night was quiet", () => {
    useGame.setState({ recap: { ...busy(), items: [], changes: [], notable: false, nights: [3] } });
    render(<RecapSheet />);
    expect(screen.getByTestId("recap-quiet")).toBeInTheDocument();
    expect(screen.queryByTestId("recap-more")).toBeNull();
  });

  it("names others' lobbying of the player's bill and the town's own stories in their groups (small notes 9)", () => {
    const items: RecapItemView[] = [
      { group: "lobby", text: { key: "recap-lobby-mine-against", args: { name: "Ada Brook", more: "0", n: "2", policy: "Bus lanes" } }, why: [], to: { type: "person", character: 12 } },
      { group: "lobby", text: { key: "recap-lobby-for", args: { name: "Tom Vale", more: "1", n: "3", policy: "Park fees" } }, why: [], to: { type: "person", character: 14 } },
      { group: "press", text: { key: "headline-arc-flood-wall", args: { hood: "Quarryrow" } }, why: [], to: null },
    ] as unknown as RecapItemView[];
    useGame.setState({ recap: { ...busy(), items, changes: [] } });
    render(<RecapSheet />);
    const sheet = screen.getByTestId("recap");
    expect(within(sheet).getAllByRole("heading", { level: 3 }).map((h) => h.textContent)).toEqual(["Lobbying", "In the papers"]);
    expect(within(screen.getByTestId("recap-group-lobby")).getByText("Ada Brook lobbied 2 members against your bill, Bus lanes.")).toBeInTheDocument();
    expect(within(screen.getByTestId("recap-group-lobby")).getByText("Tom Vale and one other lobbied 3 members for Park fees, which comes to your vote.")).toBeInTheDocument();
    expect(within(screen.getByTestId("recap-group-press")).getByText("Flood wall for Quarryrow voted through")).toBeInTheDocument();
  });

  it("groups by first appearance without reordering within a group", () => {
    const a = ask(1);
    const v = busy().items[0] as RecapItemView;
    const b = ask(2);
    expect(grouped([a, v, b], 3).map((g) => [g.group, g.items.length])).toEqual([
      ["ask", 2],
      ["vote", 1],
    ]);
  });
});
