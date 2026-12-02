// An optional member of an arc's cast is named only when cast: the engine
// sends `<role>_cast` (`yes` or `no`) for each optional role of the arc
// (mandate_sim::arcs::cast::presence), and a line selects on it. Rendered
// here with the real English text: the person's name when present, the
// fallback line when absent, and never a missing key or a bare argument.
import { englishTranslator } from "./englishLocale";

const tr = englishTranslator();
const clean = (s: string) => s.replace(/[⁨⁩]/g, "");

function render(key: string, args: Record<string, string>): string {
  const out = clean(tr.event(key, args));
  expect(out).not.toContain("⟦");
  expect(out).not.toMatch(/\{\s*\$|\$[a-z_]+/);
  return out;
}

describe("an optional cast member in arc text", () => {
  const sinkhole = { hood: "Roserfield", plant_key: "plant-name-place", stem: "Roserfield", works_key: "works-ore_mine", day: "1", month_key: "month-1", away: "996" };

  it("names the sinkhole's old hand when there is one", () => {
    const out = render("arc-sinkhole-dropped", { ...sinkhole, hand: "Kerstin Wexlerwell", hand_cast: "yes" });
    expect(out).toContain("Kerstin Wexlerwell worked the seam");
    expect(out).not.toContain("Nobody on the street");
  });

  it("says nobody remembers the galleries when there is no old hand", () => {
    const out = render("arc-sinkhole-dropped", { ...sinkhole, hand_cast: "no" });
    expect(out).toContain("Nobody on the street remembers where the galleries ran.");
  });

  const favour = { creditor: "Ada Marsh", law: "the parking bill", clock_day: "3", clock_month_key: "month-4", bind: "party" };

  it("names the favour's colleague who could give the creditor a vote", () => {
    const out = render("arc-favour-called-in", { ...favour, colleague: "Tom Reyes", colleague_cast: "yes" });
    expect(out).toContain("Tom Reyes, of your own party, could give them a vote in your place.");
  });

  it("says nobody in the party has a vote to give when there is no colleague", () => {
    const out = render("arc-favour-called-in", { ...favour, colleague_cast: "no" });
    expect(out).toContain("Nobody else in your party has a vote to give them.");
    expect(out).not.toContain("could give them");
  });
});
