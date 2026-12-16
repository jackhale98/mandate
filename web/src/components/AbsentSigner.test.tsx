// A silent signer is absent (owner, 2026-12-16): a player who holds the office that signs a bill and declares nothing
// by the day is absent, and the bill goes on by the constitution's rule for an unsigned bill. The engine decides all
// of it (`BillView.player_signs`, `signer_absent`, `VoteView.unsigned`, the recap's keys); the UI renders it with the
// real English locale, with no raw key or placeholder.
import { fireEvent, render, screen } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { BillCard, ForecastAbsent } from "./BillCard";
import { YourVote } from "./Chamber";
import { useGame } from "../state/gameStore";
import { englishTranslator } from "../i18n/englishLocale";
import type { BillView } from "../engine/protocol/BillView";

const dir = path.join(path.dirname(fileURLToPath(import.meta.url)), "fixtures/proposal");
const engineBill = JSON.parse(readFileSync(path.join(dir, "bill.json"), "utf8")) as BillView;
const raw = /⟦|\{\s*\$|\b(ui|recap|signer)-[a-z_]+(-[a-z_]+)*\b/;

function bill(over: Partial<BillView> = {}): BillView {
  return { ...engineBill, ...over } as BillView;
}

describe("a silent signer is absent", () => {
  beforeEach(() => {
    useGame.setState({ tr: englishTranslator(), busy: false });
  });

  it("says what becomes of the bill unsigned while the player has neither signed nor vetoed it", () => {
    const { rerender } = render(<ForecastAbsent bill={bill({ status: "under_consideration", player_signs: true, signer_absent: "becomes_law", player_absent: false })} />);
    expect(screen.getByTestId("signer-absent")).toHaveTextContent("Until you sign or veto it, you are absent: left unsigned by the day, it becomes law without your signature.");
    rerender(<ForecastAbsent bill={bill({ status: "under_consideration", player_signs: true, signer_absent: "pocket_veto", player_absent: false })} />);
    expect(screen.getByTestId("signer-absent")).toHaveTextContent("it dies (a pocket veto).");
    rerender(<ForecastAbsent bill={bill({ status: "under_consideration", player_signs: true, player_absent: false, my_vote: "yes" })} />);
    expect(screen.queryByTestId("signer-absent")).toBeNull();
    expect(document.body).not.toHaveTextContent(raw);
  });

  it("offers a signature, a veto or leaving it unsigned, and they can still choose before the day", () => {
    const perform = vi.fn(() => Promise.resolve());
    useGame.setState({ perform: perform as never });
    render(<YourVote bill={bill({ status: "under_consideration", can_vote: true, my_vote: null, player_signs: true, signer_absent: "becomes_law" })} />);
    expect(screen.getByText("Your signature")).toBeInTheDocument();
    expect(screen.getByTestId("your-vote")).not.toHaveTextContent(/to vote/);
    for (const label of ["Sign it", "Veto it", "Leave it unsigned"]) expect(screen.getByRole("button", { name: label })).toBeEnabled();
    fireEvent.click(screen.getByRole("button", { name: "Veto it" }));
    expect(perform).toHaveBeenCalledWith({ type: "cast_vote", policy: engineBill.id, vote: "no" });
    expect(document.body).not.toHaveTextContent(raw);
  });

  it("shows on the bill that the player did not sign it", () => {
    const votes = [
      { date: engineBill.votes[0]?.date ?? { day: 1, month: 3, year: 2021 }, stage: 0, yes: 9, no: 4, passed: true, veto: false },
      { date: engineBill.votes[0]?.date ?? { day: 8, month: 3, year: 2021 }, stage: 1, yes: 0, no: 0, passed: true, veto: false, absent: true, unsigned: true },
    ] as BillView["votes"];
    const { rerender } = render(<BillCard bill={bill({ status: "enacted", votes })} template={undefined} town={{ wards: [], neighborhoods: [] } as never} />);
    fireEvent.click(screen.getByRole("button", { name: "Why?" }));
    expect(screen.getByTestId("vote-unsigned")).toHaveTextContent("Not signed: it became law without your signature (you were absent)");
    const died = [votes[0], { ...votes[1], passed: false, veto: true }] as BillView["votes"];
    rerender(<BillCard bill={bill({ status: "ended", end_reason: "vetoed", votes: died })} template={undefined} town={{ wards: [], neighborhoods: [] } as never} />);
    expect(screen.getByTestId("vote-unsigned")).toHaveTextContent("Not signed: it died unsigned, a pocket veto (you were absent)");
    expect(screen.getByTestId(`bill-${engineBill.id}`)).not.toHaveTextContent(raw);
  });

  it("words the recap's line and its Why? as the absent vote's are", () => {
    const tr = englishTranslator();
    expect(tr.t("recap-you-absent-signer")).toBe("You were absent: you had neither signed nor vetoed it.");
    expect(tr.event("recap-vote-unsigned", { stage: "Final signature", policy: "Parks" })).toBe("Final signature: Parks became law without a signature.");
    expect(tr.event("recap-vote-pocket-veto", { stage: "Final signature", policy: "Parks" })).toBe("Final signature: Parks died unsigned (a pocket veto).");
    expect(tr.t("signer-absent")).toBe("absent until you sign or veto it");
  });
});

// Asking around passes on gossip sometimes (DEC-091, amended 2026-12-16): the outcome and the answer name whom it is
// about and what, from the engine's `fact_key`.
describe("gossip heard when asking around", () => {
  it("names the person and the fact, and says it is one person's word", () => {
    const tr = englishTranslator();
    const args = { name: "Dana Price", about: "Pavel Rowe", fact_key: "gossip-fact-owes", other: "Iris Cobb" };
    expect(tr.event("outcome-secret-gossip", args)).toBe("Dana Price passed on some gossip: Pavel Rowe owes Iris Cobb a favor. It's one person's word.");
    expect(tr.event("talk-secret-told-gossip", args)).toBe("Only what's going round: Pavel Rowe owes Iris Cobb a favor.");
    expect(tr.event("talk-secret-told-gossip", { about: "Pavel Rowe", fact_key: "gossip-fact-hides" })).toBe("Only what's going round: Pavel Rowe has something to hide.");
  });
});
