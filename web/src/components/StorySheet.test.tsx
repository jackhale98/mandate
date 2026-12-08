import { fireEvent, render, screen, within } from "@testing-library/react";
import { StorySheet } from "./StorySheet";
import { useGame } from "../state/gameStore";
import { englishTranslator } from "../i18n/englishLocale";
import { useWhy } from "./why/whyStore";
import type { DateView } from "../engine/protocol/DateView";
import type { StoryView } from "../engine/protocol/StoryView";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

// The engine's answer to "Why?" is not awaited here: the control only has to ask.
const request = vi.fn(() => new Promise(() => undefined));
vi.mock("../engine/client", async (original) => ({
  ...(await original<typeof import("../engine/client")>()),
  engine: () => ({ request }),
}));

const date = (day: number): DateView => ({ day_number: 737000 + day, year: 2031, month: 3, day });

function story(): StoryView {
  return {
    profile_key: "",
    chapter: null,
    chapters: [],
    tension: 0.4,
    storylines: [
      {
        arc: 3,
        title_key: "ui-storylines",
        ended: null,
        next: null,
        args: {},
        stages: [{ id: 501, date: date(2), text_key: "event-chapter-began", args: { kind_key: "chapter-kind-session" }, event: 501 }],
      },
    ],
    // A fact the log still keeps the event of, and one it no longer does.
    entries: [
      { id: 12, date: date(9), text_key: "event-chapter-began", args: { kind_key: "chapter-kind-campaign" }, event: 640 },
      { id: 11, date: date(4), text_key: "event-chapter-began", args: { kind_key: "chapter-kind-session" } },
    ],
    past: [],
  } as StoryView;
}

describe("the story sheet's Why? (M6 note 24)", () => {
  beforeEach(() => {
    useGame.setState({ tr: englishTranslator(), story: story(), asks: null });
    useWhy.setState({ open: null });
    request.mockClear();
  });

  it("offers Why? on a recent line, asking about the event it was recorded with", () => {
    render(<StorySheet />);
    const lines = screen.getAllByTestId("story-entry");
    expect(lines).toHaveLength(2);
    const why = within(lines[0] as HTMLElement).getByTestId("why-button");
    // The line's id is a fact; the control names the event.
    expect(why).toHaveAttribute("data-event", "640");
    expect(why).toHaveAccessibleName(/^Why\? \(.+\)$/);
    fireEvent.click(why);
    expect(request).toHaveBeenCalledWith({ kind: "query", payload: { type: "why", event: 640, depth: null } });
    // A line whose event the log no longer keeps has no control.
    expect(within(lines[1] as HTMLElement).queryByTestId("why-button")).toBeNull();
  });

  it("renders each stage with its own arguments, and the title with the storyline's", () => {
    const s = story();
    const plant = { plant_key: "plant-name-place", stem: "Mireenwick", works_key: "works-creamery" };
    s.storylines = [
      {
        arc: 4,
        title_key: "arc-water",
        ended: null,
        next: null,
        // Every stage's arguments (the engine's merge): the title names the plant.
        args: { ...plant, hood: "Old Hill", month: "May" },
        stages: [
          { id: 601, date: date(2), text_key: "arc-water-colour", args: { ...plant, hood: "Old Hill", month: "March" }, event: 601 },
          { id: 602, date: date(9), text_key: "arc-water-colour", args: { ...plant, hood: "Low End", month: "May" }, event: 602 },
        ],
      },
    ];
    useGame.setState({ story: s });
    render(<StorySheet />);
    const arc = screen.getByTestId("story-arc");
    expect(within(arc).getByTestId("story-open-arc")).toHaveTextContent("the brook below the Mireenwick creamery");
    const stages = screen.getAllByTestId("story-stage");
    expect(stages[0]).toHaveTextContent(/since March, and Old Hill/);
    expect(stages[1]).toHaveTextContent(/since May, and Low End/);
    expect(screen.getByTestId("story-sheet")).not.toHaveTextContent(/⟦|\{\s*\$/);
  });

  it("offers Why? on a storyline's stage", () => {
    render(<StorySheet />);
    const stage = screen.getByTestId("story-stage");
    const why = within(stage).getByTestId("why-button");
    expect(why).toHaveAttribute("data-event", "501");
    expect(screen.getByTestId("story-sheet")).not.toHaveTextContent(/⟦|\{\s*\$/);
  });
});

describe("the story sheet's schemes (E4)", () => {
  it("shows a known scheme's next move under its stages, and none for other arcs", () => {
    const file = path.join(path.dirname(fileURLToPath(import.meta.url)), "fixtures/pocket/story-scheme.json");
    const v = JSON.parse(readFileSync(file, "utf8")) as StoryView;
    useGame.setState({ tr: englishTranslator(), story: v, asks: null });
    render(<StorySheet />);
    const withMove = v.storylines.filter((s) => s.next !== null);
    expect(withMove.length).toBeGreaterThan(0);
    const lines = screen.getAllByTestId("story-next-move");
    expect(lines).toHaveLength(withMove.length);
    for (const l of lines) {
      expect(l.textContent).toMatch(/likely /);
      expect(l.textContent).not.toContain("⟦");
    }
  });
});
