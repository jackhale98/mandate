import { Translator } from "./fluent";

describe("Translator", () => {
  const tr = new Translator("en", "hello = Hi { $name }\nturns = { $n ->\n [one] one turn\n *[other] { $n } turns\n}\n");

  it("formats arguments and plurals", () => {
    expect(tr.t("hello", { name: "Ada" })).toBe("Hi Ada");
    expect(tr.t("turns", { n: 1 })).toBe("one turn");
    expect(tr.t("turns", { n: 3 })).toBe("3 turns");
  });

  it("gives a sum of money from the engine the game's money format (2026-12-17)", () => {
    const t2 = new Translator("en", "paid = It has paid { $money }; { $then_money } a year; { $amount } homes\n");
    expect(t2.event("paid", { money: "1240", then_money: "2500000", amount: "1240" })).toBe("It has paid 1,240; 2.5M a year; 1,240 homes");
  });

  it("selects plurals for engine counts, which arrive as strings", () => {
    expect(tr.event("turns", { n: "1" })).toBe("one turn");
    expect(tr.event("turns", { n: "4" })).toBe("4 turns");
  });

  it("renders key arguments first, with the plain arguments (an outlet's name)", () => {
    const t2 = new Translator("en", "outlet = { $outlet_place } Regional News\nstory = { $outlet } has it: { $fact }\nfact = a bribe\n");
    expect(t2.event("story", { outlet_key: "outlet", outlet_place: "Iverland", fact_key: "fact" })).toBe("Iverland Regional News has it: a bribe");
  });

  it("renders a key argument that names keys of its own (a retold headline)", () => {
    const t3 = new Translator(
      "en",
      "heard = Did you see it? '{ $headline }.'\nhl = { $town } passes the { $policy } bill\npol = Local wage floor\n",
    );
    expect(t3.event("heard", { headline_key: "hl", policy_key: "pol", town: "Iverland" })).toBe(
      "Did you see it? 'Iverland passes the Local wage floor bill.'",
    );
  });

  it("renders keys nested three deep (an arc's title names a plant, whose name names its works)", () => {
    const t5 = new Translator(
      "en",
      "raised = A matter has opened in { $place }: { $title }.\narc-water = the brook below { $plant }\nplant-name-place = the { $stem } { $works }\nworks-sawmill = sawmill\n",
    );
    expect(
      t5.event("raised", { place: "Mireenwick", title_key: "arc-water", plant_key: "plant-name-place", works_key: "works-sawmill", stem: "Mireenwick" }),
    ).toBe("A matter has opened in Mireenwick: the brook below the Mireenwick sawmill.");
  });

  it("renders a key argument by its full name too (a policy family's `$hazard_key`, `$industry_talk_key`)", () => {
    const t7 = new Translator(
      "en",
      "desc = Only { $industry_talk_key } are touched, not { $hazard_key } or { $industry }.\ntalk-steel = the steel and the foundries\nind = Metals\nflood = flooding\n",
    );
    expect(t7.event("desc", { industry_talk_key: "talk-steel", industry_key: "ind", hazard_key: "flood" })).toBe(
      "Only the steel and the foundries are touched, not flooding or Metals.",
    );
  });

  it("stops on keys that name each other (no endless passes)", () => {
    const t6 = new Translator("en", "a = <{ $b }>\nb = [{ $a }]\nline = { $a }\n");
    expect(t6.event("line", { a_key: "a", b_key: "b" })).toMatch(/^<\[/);
  });

  it("groups large counts and amounts by the locale, from the engine's strings and the UI's numbers", () => {
    const t4 = new Translator(
      "en",
      "lost = A plant closed: { $jobs } jobs lost.\nraised = You raised { $amount }.\nin = In { $year } the town had { $population } people.\nward = the voters of ward { $number }\nbig = { $n -> \n [one] one home\n *[other] { $n } homes\n}\nseed = Seed { $seed }, run { $run_id }\n",
    );
    expect(t4.event("lost", { jobs: "16857" })).toBe("A plant closed: 16,857 jobs lost.");
    expect(t4.t("lost", { jobs: 16857 })).toBe("A plant closed: 16,857 jobs lost.");
    expect(t4.event("raised", { amount: "1250000" })).toBe("You raised 1,250,000.");
    expect(t4.event("lost", { jobs: "-1200" })).toBe("A plant closed: -1,200 jobs lost.");
    expect(t4.event("big", { n: "2400" })).toBe("2,400 homes");
    expect(t4.event("big", { n: "1" })).toBe("one home");
    // Small numbers are as they were.
    expect(t4.event("lost", { jobs: "120" })).toBe("A plant closed: 120 jobs lost.");
    // Labels made of digits are written as they are: years, ward and house numbers, seeds and ids.
    expect(t4.event("in", { year: "2031", population: "48210" })).toBe("In 2031 the town had 48,210 people.");
    expect(t4.t("in", { year: 2031, population: 48210 })).toBe("In 2031 the town had 48,210 people.");
    expect(t4.t("ward", { number: "1204" })).toBe("the voters of ward 1204");
    expect(t4.t("seed", { seed: "20260", run_id: "123456" })).toBe("Seed 20260, run 123456");
    // Money the UI already formatted, and figures with a sign or a point, are passed through: never formatted twice.
    expect(t4.t("raised", { amount: "1,250,000" })).toBe("You raised 1,250,000.");
    expect(t4.t("raised", { amount: "1.3M" })).toBe("You raised 1.3M.");
    expect(t4.t("lost", { jobs: "+1500" })).toBe("A plant closed: +1500 jobs lost.");
    expect(t4.t("lost", { jobs: "007" })).toBe("A plant closed: 007 jobs lost.");
  });

  it("makes missing keys visible", () => {
    expect(tr.t("nope")).toBe("⟦nope⟧");
    expect(tr.has("hello")).toBe(true);
  });
});
