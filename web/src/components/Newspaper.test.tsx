import { render, screen, within } from "@testing-library/react";
import { Headlines, Newspaper } from "./Newspaper";
import { useGame } from "../state/gameStore";
import { englishTranslator } from "../i18n/englishLocale";
import type { ArticleView } from "../engine/protocol/ArticleView";
import type { NewspaperView } from "../engine/protocol/NewspaperView";
import type { OutletView } from "../engine/protocol/OutletView";

const outlet: OutletView = { id: 0, name_key: "outlet-local_paper", place: "The Iverland Courier", kind: "town", credibility: "high" };
const date = { day_number: 737010, year: 2031, month: 4, day: 12 };

/** A story about the player's work (E5), as the engine sends it. */
function work(id: number, kind: string, framing: string, args: Record<string, string>): ArticleView {
  return {
    id,
    outlet,
    date,
    headline_key: `headline-work-${kind}`,
    text_key: `story-work-${kind}`,
    args: { name: "Ana Ruiz", town: "Iverland", framing, ...args },
    framing,
    about_you: true,
    event: 900 + id,
  };
}

const law = { policy_key: "policy-transit", yes: "5", no: "2" };

describe("the paper on the player's work (E5)", () => {
  beforeEach(() => useGame.setState({ tr: englishTranslator() }));

  it("runs the headline and the line in each paper's slant, with nothing raw", () => {
    const n: NewspaperView = {
      outlets: [outlet],
      articles: [
        work(1, "law-sponsored", "sympathetic", law),
        work(2, "law-sponsored", "hostile", law),
        work(3, "promise-kept", "straight", { ask_key: "promise-no-tax-rise" }),
        work(4, "ask-broken", "hostile", { ask_key: "ask-colleague-event" }),
        work(5, "repair", "straight", { fault_key: "fault-pothole-name", hood: "Old Hill" }),
      ],
    };
    render(<Newspaper n={n} />);
    const items = screen.getAllByTestId("article");
    expect(items).toHaveLength(5);
    const text = (i: number) => within(items[i] as HTMLElement).getByTestId("article-text");
    expect(items[0]).toHaveTextContent("brought in by Ana Ruiz");
    expect(text(0)).toHaveTextContent("A good day for Iverland");
    expect(text(1)).toHaveTextContent("The paper doubts Iverland will see much for it");
    expect(items[2]).toHaveTextContent("Promise kept: Ana Ruiz on “No rise in taxes”");
    expect(text(4)).toHaveTextContent("Ana Ruiz had the pothole in Old Hill moved up the repair queue");
    expect(screen.getByTestId("newspaper")).not.toHaveTextContent(/⟦|\{\s*\$/);
  });

  it("names the deed in the pocket's headlines", () => {
    render(<Headlines news={[work(6, "repair", "sympathetic", { fault_key: "fault-drain-name", hood: "Low End" })]} />);
    expect(screen.getByTestId("pocket-news")).toHaveTextContent("Ana Ruiz gets the blocked drain in Low End fixed");
  });
});
