import { render, screen } from "@testing-library/react";
import { FinanceCase } from "./FinanceCase";
import { useGame } from "../state/gameStore";
import { englishTranslator } from "../i18n/englishLocale";
import type { FinanceCaseView } from "../engine/protocol/FinanceCaseView";

const found = { day_number: 737010, year: 2031, month: 4, day: 12 };
const reports = { day_number: 737040, year: 2031, month: 5, day: 12 };

const view = (stage: string, extra: Partial<FinanceCaseView> = {}): FinanceCaseView => ({
  size_pct: 3,
  found,
  stage,
  recovered: false,
  event: 41,
  ...extra,
});

describe("the missing money in the town's budget", () => {
  beforeEach(() => useGame.setState({ tr: englishTranslator() }));

  it("says each stage of the case in the engine's words, with nothing raw", () => {
    for (const stage of ["found", "inquiry", "taken", "error"]) {
      const { unmount } = render(<FinanceCase c={view(stage, stage === "inquiry" ? { reports } : {})} />);
      const box = screen.getByTestId("finance-case");
      expect(box).toHaveAttribute("data-stage", stage);
      expect(box.textContent).toContain("3%");
      expect(box.textContent).not.toMatch(/[{}$]|finance-case-/);
      unmount();
    }
  });

  it("dates the find, or the inquiry's report while it sits", () => {
    const { unmount } = render(<FinanceCase c={view("found")} />);
    expect(screen.getByTestId("finance-case").textContent).toContain("2031");
    expect(screen.getByTestId("finance-case").textContent).toMatch(/April/);
    unmount();
    render(<FinanceCase c={view("inquiry", { reports })} />);
    expect(screen.getByTestId("finance-case").textContent).toMatch(/May/);
  });

  it("asks Why? of the case's latest event, and says a recovery", () => {
    render(<FinanceCase c={view("taken", { recovered: true })} />);
    expect(screen.getByTestId("why-button")).toHaveAttribute("data-event", "41");
    expect(screen.getByTestId("finance-case").textContent).toContain("recovered");
  });

  it("offers no Why? when the engine names no event", () => {
    const { event: _, ...none } = view("found");
    render(<FinanceCase c={none} />);
    expect(screen.queryByTestId("why-button")).toBeNull();
  });
});
