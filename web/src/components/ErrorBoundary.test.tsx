import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { useReport } from "../state/reportStore";
import { useGame } from "../state/gameStore";
import { ErrorBoundary } from "./ErrorBoundary";
import { SaveTrouble } from "./SaveTrouble";

afterEach(() => {
  cleanup();
  useGame.setState({ saveTrouble: null, run: null });
});

it("a part that cannot be drawn leaves the rest, says so, and is kept for the report", () => {
  const quiet = vi.spyOn(console, "error").mockImplementation(() => {});
  useReport.setState({ errors: [] });
  const Broken = (): never => {
    throw new Error("chunk did not load");
  };
  render(
    <>
      <p>the rest</p>
      <ErrorBoundary inline message="ui-fault-street" fallback="The street could not be shown.">
        <Broken />
      </ErrorBoundary>
    </>,
  );
  expect(screen.getByText("the rest")).toBeTruthy();
  expect(screen.getByRole("alert").textContent).toContain("The street could not be shown.");
  expect(screen.getByRole("button", { name: "Reload" })).toBeTruthy();
  expect(useReport.getState().errors[0]?.message).toContain("chunk did not load");
  quiet.mockRestore();
});

it("behind another tab, the one way on is the latest save", () => {
  const continueRun = vi.fn(async () => {});
  useGame.setState({ run: { runId: "r", mode: "ironman", revision: 4 }, saveTrouble: "elsewhere", busy: false, continueRun });
  render(<SaveTrouble />);
  expect(screen.getByRole("alertdialog").getAttribute("aria-modal")).toBe("true");
  act(() => screen.getByTestId("save-open-latest").click());
  expect(continueRun).toHaveBeenCalledWith("r");
});
