// A decision put to the player by whoever asks (DEC-121): what they say where
// it happens, page by page; from afar the same decision without their words,
// and a way to them; the costs before the choice, and what it did after.
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import type { DecisionView } from "../engine/protocol/DecisionView";
import type { PersonRefView } from "../engine/protocol/PersonRefView";
import { Translator } from "../i18n/fluent";
import { englishFtl } from "../i18n/englishLocale";
import { useGame } from "../state/gameStore";
import { DecisionSheet } from "./DecisionSheet";

const tr = new Translator(
  "en",
  `${englishFtl()}
test-title = the clinic's roof
test-situation = the clinic in { $place } needs a roof.
test-ask = "It rained on a patient today."
test-you = "How long has it been like that?"
test-ask-2 = "Since before either of us."
test-pay = Pay for the roof
test-wait = Ask them to wait
test-paid = the roof is on the list for this month.
test-gain = The clinic stays open.
test-cost = It comes out of the repairs budget.
test-both = The hospital hears about it.
test-role = Doctor
`,
);
const doctor: PersonRefView = { id: 7, ambient_slot: null, name: "Ada Holt", role_key: "test-role", tier: "named", level: "known", rumoured: false, can_talk: false, has_news: false, elder: false, against: false };
const place = { location: { town: 1, place: 4 }, kind_key: "place-clinic", name: "Harbor Clinic", hood: "Kingsrow" };
const line = (key: string, tone: string) => ({ key, args: {}, tone });
const option = (id: string, over: object = {}) => ({ id, label_key: `test-${id}`, costs: [], gains: [], mixed: [], unavailable_key: null, impact: null, ...over });

function decision(over: object = {}, here = true): DecisionView {
  return {
    id: 3,
    kind: "significant",
    status: "pending",
    title_key: "test-title",
    situation_key: "test-situation",
    args: { place: "Pellholm" },
    storyline_key: null,
    storyline_args: {},
    deadline: { day_number: 20, year: 2030, month: 4, day: 20 },
    days_left: 6,
    default_option: "wait",
    people: [doctor],
    reasons: [],
    scene: {
      place,
      here,
      speaker: doctor,
      beats: here
        ? [
            { speaker: "Ada Holt", person: doctor, key: "test-ask", quote: null },
            { speaker: "", person: null, key: "test-you", quote: null },
            { speaker: "Ada Holt", person: doctor, key: "test-ask-2", quote: null },
          ]
        : [],
    },
    options: [option("pay", { gains: [line("test-gain", "gain")], costs: [line("test-cost", "cost")], mixed: [line("test-both", "mixed")] }), option("wait")],
    aftermath: null,
    ...over,
  } as unknown as DecisionView;
}

const answer = vi.fn(() => Promise.resolve());
const visit = vi.fn(() => Promise.resolve());
const openDecision = vi.fn(() => Promise.resolve());
function show(d: DecisionView) {
  useGame.setState({ tr, busy: false, quickMode: true, decision: d, answer, visit, openDecision } as never);
  render(<DecisionSheet />);
  const sheet = screen.getByTestId("decision-sheet");
  expect(sheet.textContent).not.toContain("⟦");
  return sheet;
}
beforeEach(() => [answer, visit, openDecision].forEach((f) => f.mockClear()));
afterEach(() => {
  cleanup();
  useGame.setState({ decision: null, quickMode: false });
});

describe("a decision", () => {
  it("where it happens, the one who asks says it page by page, over the choices", () => {
    const sheet = show(decision());
    expect(screen.getByTestId("decision-speaker").textContent).toBe("Ada Holt");
    const bubble = () => screen.getByTestId("decision-bubble");
    expect(bubble().textContent).toContain("It rained on a patient");
    // The options are there from the first line on: nobody has to sit through it.
    expect(within(sheet).getByTestId("option-pay")).toBeTruthy();
    fireEvent.click(screen.getByTestId("decision-more"));
    expect(bubble().textContent).toContain("How long");
    expect(bubble().className).toContain("dlg-bubble-player");
    fireEvent.click(screen.getByTestId("decision-more"));
    expect(bubble().textContent).toContain("Since before either of us");
    expect(screen.queryByTestId("decision-more")).toBeNull();
    // All of it, in order, for a screen reader.
    expect([...screen.getByTestId("decision-scene").querySelectorAll("li")].map((l) => l.textContent)).toEqual([
      'Ada Holt: "It rained on a patient today."',
      '"How long has it been like that?"',
      'Ada Holt: "Since before either of us."',
    ]);
    expect(screen.queryByTestId("decision-go")).toBeNull();
  });

  it("states each option's gains and costs with its button, and what happens without an answer", () => {
    show(decision());
    const pay = screen.getByTestId("option-pay");
    const trade = document.getElementById(pay.getAttribute("aria-describedby") ?? "") as HTMLElement;
    expect(trade.textContent).toContain("The clinic stays open.");
    expect(trade.textContent).toContain("It comes out of the repairs budget.");
    expect(within(trade).getByTestId("option-pay-mixed").textContent).toContain("The hospital hears about it.");
    expect(screen.getByTestId("decision-options").textContent).toContain("If you don't answer: Ask them to wait");
    expect(screen.getByTestId("decision-deadline").textContent).toContain("Decide by");
    fireEvent.click(pay);
    expect(answer).toHaveBeenCalledWith(3, "pay");
  });

  it("from afar: their face, none of their words, and the way to them", () => {
    show(decision({}, false));
    expect(screen.getByTestId("decision-speaker").textContent).toBe("Ada Holt");
    expect(screen.queryByTestId("decision-bubble")).toBeNull();
    expect(screen.queryByTestId("decision-scene")).toBeNull();
    const go = screen.getByTestId("decision-go");
    expect(go.textContent).toContain("Ada Holt");
    fireEvent.click(go);
    // There, they put it to the player: the decision opens again.
    expect(visit).toHaveBeenCalledWith(place.location, expect.any(Function));
  });

  it("an option that cannot be taken says why and cannot be pressed", () => {
    show(decision({ options: [option("pay", { unavailable_key: "ui-dlg-out-of-time" }), option("wait")] }));
    expect((screen.getByTestId("option-pay") as HTMLButtonElement).disabled).toBe(true);
    expect((screen.getByTestId("option-wait") as HTMLButtonElement).disabled).toBe(false);
  });

  it("once answered: what it did, no choices, and on", () => {
    show(decision({ status: "answered", aftermath: { event: null, by_default: false, label_key: "test-pay", key: "test-paid", lines: [line("test-gain", "gain")] } }));
    expect(screen.getByTestId("decision-aftermath").textContent).toContain("The roof is on the list");
    expect(screen.queryByTestId("decision-options")).toBeNull();
    expect(screen.queryByTestId("decision-bubble")).toBeNull();
    fireEvent.click(screen.getByTestId("decision-done"));
  });
});
