import { fireEvent, render, screen, within } from "@testing-library/react";
import { englishTranslator } from "../i18n/englishLocale";
import type { SaveMetaDto } from "../engine/protocol/SaveMetaDto";
import type { RunSummary } from "../persistence/saveStore";
import { useGame } from "../state/gameStore";
import { OFFERED_KEY, useSettings } from "../state/settings";
import { QuickModeOffer } from "../components/settings/Settings";
import { runWho, Title } from "./Title";

const meta = (turn: number): SaveMetaDto => ({
  format_version: 10, run_id: "r", revision: turn, parent_revision: null, device_id: "d", saved_at: "2026-01-01T00:00:00Z", engine_version: "0.1.0", content_hash: "c", protocol_version: 1,
  run_mode: "ironman", seed: "1", date: { day_number: 7, year: 2020, month: 3, day: 4 }, turn,
});
const run = (id: string, turn: number, over: Partial<RunSummary> = {}): RunSummary => ({ runId: id, mode: "ironman", status: "active", revision: turn, meta: meta(turn), updatedAt: `2026-01-0${turn}T00:00:00Z`, name: "Larkowick", ...over });
const zeno = { name: "Zeno Dell", roleKey: "role-private", home: "Larkowick" };

function setup(runs: RunSummary[]) {
  const fillRunNames = vi.fn(() => Promise.resolve());
  const draftGame = vi.fn(() => Promise.resolve());
  const newGame = vi.fn(() => Promise.resolve());
  const storytellers = [
    { id: "teller.a", name_key: "ui-mode-ironman", desc_key: "ui-mode-ironman-help", default: false },
    { id: "teller.b", name_key: "ui-mode-story", desc_key: "ui-mode-story-help", default: true },
  ] as ReturnType<typeof useGame.getState>["storytellers"];
  useGame.setState({ tr: englishTranslator(), runs, busy: false, scenarios: [], storytellers, progress: null, saveFormat: 10, fillRunNames, draftGame, newGame });
  // Quick mode's first-run offer (DEC-088) was answered on this device; its own test asks for it.
  localStorage.setItem(OFFERED_KEY, "1");
  useSettings.setState({ localKnowledge: false, offer: null, open: false });
  return { fillRunNames, draftGame, newGame };
}

const tr = englishTranslator();

describe("the title screen", () => {
  it("a run from an earlier version says so and offers no Continue; the newest one that opens is the main button", () => {
    setup([run("old", 5, { meta: { ...meta(5), format_version: 9 } }), run("new", 3)]);
    render(<Title />);
    const [old, current] = screen.getAllByTestId("run-row") as [HTMLElement, HTMLElement];
    expect(within(old).getByTestId("run-too-old").textContent).toBe(tr.t("ui-run-too-old"));
    expect(within(old).queryByRole("button", { name: tr.t("ui-continue") })).toBeNull();
    expect(within(old).getByRole("button", { name: tr.t("ui-delete") })).toBeTruthy();
    expect(within(current).queryByTestId("run-too-old")).toBeNull();
    expect(within(current).getByRole("button", { name: tr.t("ui-continue") }).className).toContain("btn-primary");
  });

  it("opens with the landing page's masthead and one button, Begin a career; the setup is folded, with sensible defaults", () => {
    const { draftGame } = setup([]);
    render(<Title />);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(tr.t("app-title"));
    expect(screen.getByRole("heading", { level: 2, name: tr.t("ui-front-headline") })).toBeTruthy();
    const begin = screen.getByRole("button", { name: tr.t("ui-draft-start") });
    // Folded: everything else is under "Set up your country", closed for a person.
    const fold = screen.getByTestId("setup") as HTMLDetailsElement;
    expect(fold.open).toBe(false);
    expect(within(fold).getByText(tr.t("ui-setup"))).toBeTruthy();
    expect(fold.contains(begin)).toBe(false);
    // Beside the runs' own (importing one) and the footer's, it is the only button.
    const outside = screen.getAllByRole("button").filter((b) => !fold.contains(b) && !b.closest("footer") && !b.closest("[aria-labelledby='runs']"));
    expect(outside).toEqual([begin]);
    // The quick start and the seed field are in the fold, as the browser tests use them.
    expect(fold.contains(screen.getByRole("button", { name: tr.t("ui-start") }))).toBe(true);
    expect(fold.contains(screen.getByPlaceholderText("e.g. 20260"))).toBe(true);
    expect(screen.getByText(tr.t("ui-no-runs"))).toBeTruthy();
    // Begin a career: the draft, with the fold's defaults (the default storyteller, no seed).
    fireEvent.click(begin);
    expect(draftGame).toHaveBeenCalledTimes(1);
    expect(draftGame).toHaveBeenCalledWith({ size: "medium", mode: "ironman", scenario: null, storyteller: "teller.b", localKnowledge: false });
  });

  it("the fold's choices go with Begin a career; Begin in the fold starts at once", () => {
    const { draftGame, newGame } = setup([]);
    render(<Title />);
    fireEvent.click(screen.getByText(tr.t("ui-size-small")));
    fireEvent.change(screen.getByPlaceholderText("e.g. 20260"), { target: { value: "42" } });
    fireEvent.click(screen.getByRole("button", { name: tr.t("ui-draft-start") }));
    expect(draftGame).toHaveBeenLastCalledWith(expect.objectContaining({ size: "small", seed: "42" }));
    fireEvent.click(screen.getByRole("button", { name: tr.t("ui-start") }));
    expect(newGame).toHaveBeenLastCalledWith(expect.objectContaining({ size: "small", seed: "42" }));
  });

  it("the first career on a device asks how to get around (DEC-088), once; the answer is remembered and the career starts", () => {
    const { draftGame, newGame } = setup([]);
    localStorage.removeItem(OFFERED_KEY);
    localStorage.removeItem("mandate.quickMode");
    useGame.setState({ quickMode: false });
    render(
      <>
        <Title />
        <QuickModeOffer />
      </>,
    );
    fireEvent.click(screen.getByRole("button", { name: tr.t("ui-draft-start") }));
    // Nothing starts until the question is answered.
    expect(draftGame).not.toHaveBeenCalled();
    const offer = screen.getByRole("dialog", { name: tr.t("ui-offer-title") });
    expect(document.activeElement).toBe(within(offer).getByTestId("offer-walk"));
    fireEvent.click(within(offer).getByTestId("offer-quick"));
    expect(useGame.getState().quickMode).toBe(true);
    expect(localStorage.getItem(OFFERED_KEY)).toBe("1");
    expect(draftGame).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId("quick-offer")).toBeNull();
    // Never again: the next start goes straight in.
    fireEvent.click(screen.getByRole("button", { name: tr.t("ui-start") }));
    expect(screen.queryByTestId("quick-offer")).toBeNull();
    expect(newGame).toHaveBeenCalledTimes(1);
  });

  it("Settings' local knowledge is where the fold's checkbox starts; the checkbox still changes it for one career", () => {
    const { draftGame } = setup([]);
    useSettings.setState({ localKnowledge: true });
    render(<Title />);
    const box = screen.getByTestId("local-knowledge-toggle") as HTMLInputElement;
    expect(box.checked).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: tr.t("ui-draft-start") }));
    expect(draftGame).toHaveBeenLastCalledWith(expect.objectContaining({ localKnowledge: true }));
    fireEvent.click(box);
    fireEvent.click(screen.getByRole("button", { name: tr.t("ui-draft-start") }));
    expect(draftGame).toHaveBeenLastCalledWith(expect.objectContaining({ localKnowledge: false }));
    // The default itself is unchanged.
    expect(useSettings.getState().localKnowledge).toBe(true);
  });

  it("with saves, the runs stay in view above the fold; Continue on the latest run is the primary action", () => {
    setup([run("b", 2, { player: zeno }), run("a", 1)]);
    render(<Title />);
    const fold = screen.getByTestId("setup");
    const runs = screen.getByRole("heading", { name: tr.t("ui-saved-runs") });
    expect(fold.contains(runs)).toBe(false);
    expect(runs.compareDocumentPosition(fold) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    const rows = screen.getAllByTestId("run-row");
    const buttons = rows.map((r) => within(r).getByRole("button", { name: tr.t("ui-continue") }));
    expect(buttons[0]?.className).toContain("btn-primary");
    expect(buttons[1]?.className).not.toContain("btn-primary");
    expect(screen.getByRole("button", { name: tr.t("ui-start") }).className).not.toContain("btn-primary");
  });

  it("a row says whose run it is, in the pocket header's form; a run without names shows as before and asks for them", () => {
    const { fillRunNames } = setup([run("b", 2, { player: zeno }), run("a", 1)]);
    render(<Title />);
    const [named, old] = screen.getAllByTestId("run-row") as [HTMLElement, HTMLElement];
    expect(within(named).getByTestId("run-who").textContent).toBe(`Zeno Dell · ${englishTranslator().t("role-private")} · Larkowick`);
    expect(named.textContent).toContain("Turn 2");
    expect(within(old).queryByTestId("run-who")).toBeNull();
    expect(old.textContent).toContain("Larkowick · ");
    expect(fillRunNames).toHaveBeenCalledTimes(1);
    expect(runWho(englishTranslator(), { ...zeno, roleKey: "role-private" })).toContain("Zeno Dell · ");
  });
});
