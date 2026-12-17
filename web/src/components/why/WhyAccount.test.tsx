import { fireEvent, render, screen, within } from "@testing-library/react";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import type { AccountView } from "../../engine/protocol/AccountView";
import type { ImpactLine } from "../../engine/protocol/ImpactLine";
import type { WhyView } from "../../engine/protocol/WhyView";
import { lawFixture } from "./fixture";
import { WhyButton } from "./WhyButton";
import { WhyPanel } from "./WhyPanel";
import { useWhy } from "./whyStore";

// "Why?" on a law's step lays its account beside the chain (DEC-111 §3, §6;
// task 8): what the bill said then beside what it has done, why they differ,
// and the claims made on it, scored. The engine's figures, rendered as given.
const request = vi.fn();
vi.mock("../../engine/client", async (original) => ({
  ...(await original<typeof import("../../engine/client")>()),
  engine: () => ({ request }),
}));

const cell = (over: Partial<ImpactLine>): ImpactLine => ({
  outcome: "target",
  direction: "up",
  horizon_months: 12,
  in_time: false,
  form: "exact",
  lo: 120,
  hi: null,
  unit: "count",
  key: "impact-target-homes-started",
  args: {},
  lead: false,
  tradeoff: false,
  ...over,
});

function account(): AccountView {
  return {
    policy: 4,
    name_key: "policy-affordable-housing",
    args: {},
    enacted: { day_number: 400, year: 2031, month: 3, day: 12 },
    months: 14,
    horizon_months: 12,
    rows: [
      { label_key: "ui-impact-row-target-homes-started", label_args: {}, then: cell({}), now: cell({ lo: 64 }), kind: "started" },
      {
        label_key: "ui-impact-row-homes",
        label_args: {},
        then: cell({ outcome: "homes", form: "range", lo: 70, hi: 110 }),
        now: cell({ outcome: "homes", form: "about", lo: 40 }),
        kind: "added",
      },
    ],
    gaps: [{ key: "account-gap-funding", args: { funded: "55" } }],
    sureness: "fair",
    source: { key: "impact-source-statistician", args: {} },
    level: "detailed",
    claims: [
      {
        role: "sponsor",
        who: { key: "impact-who-sponsor-named", args: { name: "Ana Reyes" } },
        line: cell({ outcome: "homes", key: "impact-homes-up", form: "about", lo: 140, args: { group: "all" } }),
        score: "overstated",
        key: "impact-claim-overstated",
        record_key: null,
      },
    ],
  };
}

describe("a law's account in Why?", () => {
  beforeEach(() => {
    useGame.setState({ tr: englishTranslator() });
    useWhy.setState({ open: null });
    request.mockReset();
  });

  it("lays what it said beside what it did, the gap's reason and the scored claims", async () => {
    const view: WhyView = { ...lawFixture(), account: account() };
    request.mockImplementation(() => Promise.resolve({ kind: "why", payload: view }));
    render(
      <>
        <WhyButton event={40} />
        <WhyPanel />
      </>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Why?" }));
    const box = await screen.findByTestId("why-account");
    expect(within(box).getByRole("heading", { level: 3 })).toHaveTextContent("What it said, and what it did");
    expect(box).toHaveTextContent("In force for 14 months; the estimate for 12 months beside it.");
    const rows = within(within(box).getByTestId("why-account-table")).getAllByRole("row").slice(1);
    expect(rows.map((r) => [...r.children].map((c) => c.textContent))).toEqual([
      ["Homes started", "120", "64 · Started"],
      ["Homes finished, net of what would be built anyway", "up 70 to 110", "up about 40 · Added (estimated)"],
    ]);
    expect(within(box).getByTestId("why-account-gaps")).toHaveTextContent("Funded at 55%, so less was done.");
    expect(within(box).getByTestId("impact-claims")).toHaveTextContent(
      "Ana Reyes, the sponsor: “About 140 more homes than there would otherwise be.” It was overstated.",
    );
    expect(box.textContent).not.toMatch(/⟦|\{\s*\$|account-|impact-/);
  });

  it("is absent where the event is not a law's", async () => {
    request.mockImplementation(() => Promise.resolve({ kind: "why", payload: lawFixture() }));
    render(
      <>
        <WhyButton event={40} />
        <WhyPanel />
      </>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Why?" }));
    await screen.findAllByTestId("why-step");
    expect(screen.queryByTestId("why-account")).toBeNull();
  });
});
