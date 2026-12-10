/// <reference types="node" />
// Playtest fixes 1 (the iPhone playtest): the countdowns' "this turn"
// (bug 1), a settled ask's status said once and the copy errors (bug 7),
// against the English locale and the engine's ask fixture.
import { render, screen } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { AskView } from "../engine/protocol/AskView";
import type { DecisionView } from "../engine/protocol/DecisionView";
import { englishTranslator } from "../i18n/englishLocale";
import { formatExpected } from "../i18n/format";
import { useGame } from "../state/gameStore";
import { AskRow } from "./asks/Asks";
import { deadlineText } from "./DecisionSheet";
import { valueText } from "./ParamSliders";

const fixture = JSON.parse(readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), "asks/asks.fixture.json"), "utf8")) as { pocket_asks: AskView[]; asks_recent: AskView[] };
const tr = englishTranslator();

describe("playtest fixes 1", () => {
  beforeEach(() => {
    useGame.setState({ tr, busy: false });
  });

  it("a deadline settled as this turn ends reads 'this turn', with no date before the bar's", () => {
    const d = { deadline: { day_number: 10, year: 2020, month: 1, day: 11 }, days_left: 0 } as DecisionView;
    expect(deadlineText(tr, d)).toBe("Decide this turn");
    expect(deadlineText(tr, { ...d, days_left: 9 })).toBe("Decide by January 11, 2020 · 9 days left");
    const offer = fixture.pocket_asks.find((a) => a.status === "offered");
    if (!offer) throw new Error("no offer in the fixture");
    render(
      <ul>
        <AskRow a={{ ...offer, days_left: 0 }} />
      </ul>,
    );
    const row = screen.getByTestId(`ask-${offer.id}`);
    expect(row.querySelector(".rw-when")?.textContent).toBe("This turn");
  });

  it("a settled ask says how it ended once, not under its title too", () => {
    const kept = fixture.asks_recent.find((a) => a.status === "kept");
    if (!kept) throw new Error("no settled ask in the fixture");
    render(
      <ul>
        <AskRow a={{ ...kept, status: "lapsed" }} />
      </ul>,
    );
    const text = screen.getByTestId(`ask-${kept.id}`).textContent ?? "";
    expect(text.split("Lapsed unanswered").length - 1).toBe(1);
  });

  it("copy: one point, a level of its range, a post by its holder's word, a whole expected count", () => {
    expect(tr.t("whip-why-ward", { lean: "left", dir: "up", points: 1 })).toBe("ward left (+1 point)");
    expect(tr.t("whip-why-ward", { lean: "left", dir: "down", points: 4 })).toBe("ward left (−4 points)");
    expect(`${tr.t("param-service-level")} ${valueText(tr, { unit_key: "unit-level", max: 5 }, "2")}`).toBe("Service level 2 of 5");
    expect(valueText(tr, { unit_key: "unit-homes-per-year", max: 900 }, "300")).toBe("300 homes / year");
    expect(tr.event("legacy-post_left", { post_key: "body-senate", role_key: "role-senator" })).toBe("Left office as Senator.");
    expect(formatExpected(15)).toBe("15");
    expect(formatExpected(6.63)).toBe("6.6");
    expect(tr.t("ui-whip", { yes: formatExpected(15), seats: 15, needed: 8 })).toBe("Expected yes 15 of 15 (needs 8)");
  });
});
