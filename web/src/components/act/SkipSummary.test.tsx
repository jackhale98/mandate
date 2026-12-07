import { fireEvent, render, screen, within } from "@testing-library/react";
import { SkipSummary } from "./SkipSummary";
import { useGame } from "../../state/gameStore";
import { englishTranslator } from "../../i18n/englishLocale";
import { useWhy } from "../why/whyStore";
import type { DateView } from "../../engine/protocol/DateView";
import type { SkipSummaryView } from "../../engine/protocol/SkipSummaryView";

// The engine's answer to "Why?" is not awaited here: the control only has to ask.
const request = vi.fn(() => new Promise(() => undefined));
vi.mock("../../engine/client", async (original) => ({
  ...(await original<typeof import("../../engine/client")>()),
  engine: () => ({ request }),
}));

const date = (day: number): DateView => ({ day_number: 737000 + day, year: 2031, month: 3, day });

function summary(): SkipSummaryView {
  const line = (text_key: string, args: Record<string, string>, event?: number) => ({ date: null, text_key, args, decision: null, event });
  return {
    target: "next_session",
    target_key: "",
    from: date(1),
    to: date(28),
    turns: 4,
    stop: { kind: "reached", text_key: "ui-skip-stop-cancelled", args: {}, interrupt: null, decision: null },
    changes: [],
    // The engine names the event of an election, a disaster and a closure (M6 note 24); a crisis has none.
    items: [
      line("skip-item-disaster", { hazard: "flood" }, 77),
      line("skip-item-plant-closure", { jobs: "120", sector_key: "ui-close" }, 78),
      line("skip-item-crisis-began", { crisis_key: "ui-close" }),
    ],
  } as unknown as SkipSummaryView;
}

describe("the skip summary's Why? (M6 note 24)", () => {
  beforeEach(() => {
    useGame.setState({ tr: englishTranslator(), skipSummary: summary() });
    useWhy.setState({ open: null });
    request.mockClear();
  });

  it("offers Why? on a disaster and a closure, on the event the summary kept", () => {
    render(<SkipSummary />);
    const rows = within(screen.getByTestId("skip-items")).getAllByRole("listitem");
    expect(rows.map((r) => within(r).queryByTestId("why-button")?.getAttribute("data-event") ?? null)).toEqual(["77", "78", null]);
    fireEvent.click(within(rows[0] as HTMLElement).getByTestId("why-button"));
    expect(request).toHaveBeenCalledWith({ kind: "query", payload: { type: "why", event: 77, depth: null } });
  });
});
