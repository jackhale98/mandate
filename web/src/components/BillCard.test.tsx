import { render, screen } from "@testing-library/react";
import { ImpactLines, NeedLine } from "./BillCard";
import { useGame } from "../state/gameStore";
import { englishTranslator } from "../i18n/englishLocale";
import type { ImpactLine } from "../engine/protocol/ImpactLine";
import type { ImpactView } from "../engine/protocol/ImpactView";
import type { SupportNeedView } from "../engine/protocol/SupportNeedView";

// What a bill does (DEC-111): the engine's estimate, rendered with the real
// English locale. The engine chooses the lines, the horizon and the rounding;
// the card formats numbers and renders keys, and no raw key or placeholder
// may reach the screen.

function line(over: Partial<ImpactLine>): ImpactLine {
  return {
    outcome: "homes",
    direction: "up",
    horizon_months: 36,
    in_time: true,
    form: "range",
    lo: 110,
    hi: 190,
    unit: "count",
    key: "impact-homes-up",
    args: { group: "all" },
    lead: true,
    tradeoff: false,
    ...over,
  };
}

function impact(over: Partial<ImpactView>): ImpactView {
  return {
    at: {
      kind: "municipality",
      tier: "local",
      id: 3,
      name: "Iverland",
      name_key: "jurisdiction-municipality",
    },
    cost: {
      yearly: 12_600_000,
      budget_pct: 9.3,
      paid_from: "squeeze",
      funded_first_pct: 24,
      funded_later_pct: 88,
      borrowed_pct: 0,
      key: "impact-cost",
      paid_key: "impact-paid-squeeze",
      room: null,
      raised: 0,
    },
    lines: [
      line({
        outcome: "target",
        form: "exact",
        lo: 580,
        hi: null,
        key: "impact-target-homes-started",
        args: { direction: "up" },
      }),
      line({}),
      line({
        outcome: "jobs",
        key: "impact-jobs-down",
        direction: "down",
        form: "about",
        lo: 40,
        hi: null,
        tradeoff: true,
      }),
      line({
        outcome: "rent",
        key: "impact-rent-flat",
        direction: "flat",
        form: "words",
        lo: null,
        hi: null,
        unit: "percent",
      }),
      // Not on the card: another horizon, for the full sheet.
      line({ horizon_months: 60, lo: 200, hi: 320, lead: false }),
    ],
    groups: [
      { group: "low", gains: true, key: "impact-gains-low" },
      { group: "older", gains: false, key: "impact-loses-older" },
      { group: "area", gains: false, key: "impact-loses-area" },
    ],
    when: [
      { key: "impact-when-first-year", args: { funded: "24" } },
      { key: "impact-when-building", args: { n: "2" } },
      { key: "impact-when-full", args: { n: "18" } },
    ],
    horizon_key: "impact-horizon-y3",
    horizon_months: 36,
    in_time: true,
    sureness: "fair",
    source: { key: "impact-source-statistician", args: {} },
    level: "detailed",
    claims: [],
    ...over,
  };
}

describe("ImpactLines", () => {
  beforeEach(() => {
    useGame.setState({ tr: englishTranslator() });
  });

  it("says what the bill does, what it costs, who gains and loses, when and how sure", () => {
    render(<ImpactLines impact={impact({})} />);
    const card = screen.getByTestId("impact");
    expect(card).toHaveTextContent("What it does");
    expect(screen.getByTestId("impact-horizon")).toHaveTextContent(
      "After three years · in time for the election",
    );
    const lines = screen.getByTestId("impact-lines").querySelectorAll("li");
    expect([...lines].map((l) => l.textContent)).toEqual([
      "580 homes started.",
      "Between 110 and 190 more homes than there would otherwise be.",
      "About 40 fewer jobs overall.",
      "No clear change in rents.",
    ]);
    expect(screen.getByTestId("impact-cost")).toHaveTextContent(
      "Costs 12.6M a year, 9.3% of the budget. More than the budget can carry: it and every other program would be funded at 88%.",
    );
    expect(screen.getByTestId("impact-groups")).toHaveTextContent(
      "People on low incomes gain. Older residents lose. Streets are dug up while it builds.",
    );
    expect(screen.getByTestId("impact-when")).toHaveTextContent(
      "Funded at 24% until the next budget. Work starts within 2 months. In full effect after 18 months. Fair estimate. The statistician's figures.",
    );
    // No raw key, no unfilled placeholder.
    expect(card.textContent).not.toMatch(/⟦|\{\s*\$|impact-/);
  });

  it("says how much of the bill this year's budget can fund, and how the rest is paid (DEC-115)", () => {
    const room = (paid_by: string | null, funded_pct: number) => ({
      room: 3_000_000,
      needs: 12_600_000,
      funded_pct,
      funded: (12_600_000 * funded_pct) / 100,
      unfunded: 12_600_000 * (1 - funded_pct / 100),
      paid_by,
      later_pct: 88,
      key: funded_pct > 0 ? "impact-room" : "impact-room-none",
      gap_key: paid_by ? "impact-room-gap" : null,
    });
    const base = impact({}).cost;
    const { rerender } = render(
      <ImpactLines
        impact={impact({ cost: { ...base, room: room("borrowing", 24) } })}
      />,
    );
    expect(screen.getByTestId("impact-room")).toHaveTextContent(
      "This year's budget can fund 24% of it: 3M of 12.6M a year. From the next budget the rest is borrowed: the town's debt grows by 9.6M a year.",
    );
    rerender(
      <ImpactLines
        impact={impact({ cost: { ...base, room: room("squeeze", 24) } })}
      />,
    );
    expect(screen.getByTestId("impact-room")).toHaveTextContent(
      "The rest waits for the next budget, which would fund every program at 88%.",
    );
    rerender(
      <ImpactLines
        impact={impact({ cost: { ...base, room: room("rates", 0) } })}
      />,
    );
    expect(screen.getByTestId("impact-room")).toHaveTextContent(
      "This year's budget has no room left for it (12.6M a year). The rest comes from the next budget: services are cut or the property tax goes up.",
    );
    rerender(
      <ImpactLines
        impact={impact({ cost: { ...base, room: room(null, 100) } })}
      />,
    );
    expect(screen.getByTestId("impact-room")).toHaveTextContent(
      /^This year's budget can fund 100% of it: 12.6M of 12.6M a year\.$/,
    );
    expect(screen.getByTestId("impact").textContent).not.toMatch(
      /⟦|\{\s*\$|impact-/,
    );
  });

  it("names sectors, classes, hazards and categories through their own keys", () => {
    render(
      <ImpactLines
        impact={impact({
          cost: {
            yearly: 0,
            budget_pct: 0,
            paid_from: "levy",
            funded_first_pct: 100,
            funded_later_pct: 100,
            borrowed_pct: 0,
            key: "impact-cost-none",
            paid_key: null,
            room: null,
            raised: 0,
          },
          lines: [
            line({
              outcome: "target",
              form: "exact",
              lo: 120,
              hi: null,
              key: "impact-target-jobs-supported",
              args: { direction: "up", sector_key: "sector-retail" },
            }),
            line({
              outcome: "sector_jobs",
              key: "impact-sector-jobs-up",
              form: "words",
              lo: null,
              hi: null,
              args: { group: "all", sector_key: "sector-retail" },
            }),
            line({
              outcome: "target",
              form: "exact",
              lo: 400,
              hi: null,
              unit: "money",
              key: "impact-target-paid",
              args: { direction: "up", class: "low" },
            }),
            line({
              outcome: "target",
              form: "exact",
              lo: 25,
              hi: null,
              unit: "percent",
              key: "impact-target-protection",
              args: { direction: "up", hazard_key: "impact-hazard-flood" },
            }),
            line({
              outcome: "target",
              form: "exact",
              lo: 8,
              hi: null,
              unit: "percent",
              key: "impact-target-service-level",
              args: {
                direction: "up",
                category_key: "impact-category-infrastructure",
              },
            }),
            line({
              outcome: "target",
              form: "exact",
              lo: 0.1,
              hi: null,
              unit: "points",
              key: "impact-target-tax-points",
              args: { direction: "down" },
            }),
            line({
              outcome: "low_income",
              key: "impact-low-income-up",
              form: "range",
              lo: 3.2,
              hi: 8,
              unit: "percent",
            }),
          ],
          groups: [],
          when: [{ key: "impact-when-at-once", args: {} }],
          in_time: false,
        })}
      />,
    );
    const text = [
      ...screen.getByTestId("impact-lines").querySelectorAll("li"),
    ].map((l) => l.textContent);
    expect(text).toEqual([
      "120 jobs supported in Retail & services.",
      "More jobs in Retail & services.",
      "Pays 400 a year to each adult on a low income.",
      "Damage from a flood is cut by 25%.",
      "Service in roads and transit rises 8%.",
      "The property tax falls by 0.1 points of a home's value.",
      "Incomes on low pay end 3.2% to 8% higher.",
    ]);
    expect(screen.getByTestId("impact-horizon")).toHaveTextContent(
      /^After three years$/,
    );
    expect(screen.getByTestId("impact-cost")).toHaveTextContent(
      /^Costs nothing to run\.$/,
    );
    expect(screen.queryByTestId("impact-groups")).toBeNull();
    expect(screen.getByTestId("impact-when")).toHaveTextContent(
      "In force from the day it passes. Fair estimate. The statistician's figures.",
    );
    expect(screen.getByTestId("impact").textContent).not.toMatch(
      /⟦|\{\s*\$|impact-/,
    );
  });

  // 2026-12-17: a bill's numbers tell one story. Nothing yet at the card's horizon is said so, the count names what it
  // counts, and the result leads again at the first later horizon, under its own heading.
  it("says nothing shows yet, and what the bill does later, under each horizon's heading", () => {
    render(
      <ImpactLines
        impact={impact({
          horizon_key: "impact-horizon-y1",
          horizon_months: 12,
          in_time: true,
          lines: [
            line({ outcome: "target", horizon_months: 12, form: "exact", lo: 300, hi: null, key: "impact-target-homes-started", args: { direction: "up" } }),
            line({ horizon_months: 12, direction: "flat", form: "none", lo: null, hi: null, key: "impact-homes-flat" }),
            line({ outcome: "target", horizon_months: 36, form: "exact", lo: 900, hi: null, key: "impact-target-homes-started", args: { direction: "up" } }),
            line({ horizon_months: 36, direction: "flat", form: "lean-up", lo: null, hi: null, key: "impact-homes-flat" }),
            line({ outcome: "target", horizon_months: 12, form: "exact", lo: 50, hi: null, key: "impact-target-extra-building", args: { direction: "up", per_year: "4" } }),
            line({ outcome: "target", horizon_months: 12, form: "none", lo: 0, hi: null, unit: "money", key: "impact-target-paid", args: { direction: "up", class: "low" } }),
          ],
        })}
      />,
    );
    expect(screen.getByTestId("impact-horizon")).toHaveTextContent(/^After a year · in time for the election$/);
    expect(screen.getByTestId("impact-horizon-later")).toHaveTextContent(/^After three years$/);
    const lists = [screen.getByTestId("impact-lines"), screen.getByTestId("impact-lines-later")];
    expect(lists.map((u) => [...u.querySelectorAll("li")].map((l) => l.textContent))).toEqual([
      [
        "300 homes started.",
        "No homes finished yet: new homes take time to build.",
        "Private builders may start 50% more homes than they do now: about 4 more a year.",
        "Pays nothing yet: this year's budget does not fund it.",
      ],
      ["900 homes started.", "Likely more homes than there would otherwise be, but not surely."],
    ]);
    expect(screen.getByTestId("impact").textContent).not.toMatch(/⟦|\{\s*\$|impact-/);
  });

  it("below the papers says no sizes, only words and the claims heard, each in its maker's name (DEC-111 §4)", () => {
    const claim = (role: string, who: Record<string, string>, lo: number, score: string | null, record: string | null) => ({
      role,
      who: { key: `impact-who-${role}${who.name ? "-named" : ""}`, args: who },
      line: line({ form: "about", lo, hi: null, lead: false }),
      score,
      key: score ? `impact-claim-${score}` : "impact-claim",
      record_key: record,
    });
    render(
      <ImpactLines
        impact={impact({
          lines: [line({ form: "words", lo: null, hi: null })],
          sureness: "none",
          source: { key: "impact-source-claims", args: {} },
          level: "heard",
          claims: [
            claim("sponsor", { name: "Ana Reyes" }, 400, null, null),
            claim("rival", { party: "Civic Union" }, 60, "understated", "impact-record-undersells"),
            claim("press", { outlet: "The Iverland Courier" }, 150, "held", null),
          ],
        })}
      />,
    );
    expect(screen.getByTestId("impact-lines")).toHaveTextContent(/^More homes than there would otherwise be\.$/);
    expect(screen.getByTestId("impact-when")).toHaveTextContent("No figures yet. Only what its backers and critics claim.");
    const claims = screen.getByTestId("impact-claims");
    expect(claims).toHaveTextContent(/^What they claim/);
    expect([...claims.querySelectorAll("li")].map((l) => l.textContent)).toEqual([
      "Ana Reyes, the sponsor: “About 400 more homes than there would otherwise be.”",
      "Civic Union, against it: “About 60 more homes than there would otherwise be.” It was understated. Tends to undersell.",
      "The Iverland Courier: “About 150 more homes than there would otherwise be.” It held up.",
    ]);
    expect(screen.getByTestId("impact").textContent).not.toMatch(/⟦|\{\s*\$|impact-/);
  });

  it("shows nothing for a bill the engine gave no estimate (a law in effect, a tier the table does not cover)", () => {
    const { container } = render(<ImpactLines impact={undefined} />);
    expect(container).toBeEmptyDOMElement();
  });
});

// F7 (M6_ENGINE_CONTRACTS §2.22): the need part of support is the engine's line
// and, at `detailed`, its figures; the card renders, it computes nothing.
describe("NeedLine", () => {
  beforeEach(() => {
    useGame.setState({ tr: englishTranslator() });
  });

  const need = (over: Partial<SupportNeedView>): SupportNeedView => ({
    band: "pressing",
    key: "need-pressing",
    concern_key: "talk-concern-housing",
    hazard: false,
    waste: false,
    level: null,
    factor: null,
    ...over,
  });

  it("names the worry in the engine's words, with no figures below detailed", () => {
    render(<NeedLine n={need({})} />);
    const p = screen.getByTestId("support-need");
    expect(p).toHaveAttribute("data-band", "pressing");
    expect(p.textContent).toMatch(/^Many here worry about .+; they see the point\.$/);
    expect(p.textContent).not.toMatch(/⟦|\{\s*\$|need-|talk-/);
  });

  it("says when those who mind the tax call it a waste, and shows the figures at detailed", () => {
    render(<NeedLine n={need({ band: "low", key: "need-low-waste", waste: true, level: 0.08, factor: 0.54 })} />);
    const p = screen.getByTestId("support-need");
    expect(p).toHaveAttribute("data-waste", "true");
    expect(p.textContent).toMatch(/call it a waste\. Need 8 of 100: values count ×0\.54\.$/);
  });

  it("renders nothing when the engine sent no need part", () => {
    const { container } = render(<NeedLine n={null} />);
    expect(container).toBeEmptyDOMElement();
  });
});
