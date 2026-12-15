import { englishTranslator } from "./englishLocale";
import { slotMarks, timeLeft } from "./format";

// Playtest 2026-12-15: "Time 1/3", "1½ left" and ●○○ disagreed. One model: whole slots and a half, the same everywhere.
describe("the time left in a turn", () => {
  it("reads whole slots and a half the same in words and in marks", () => {
    expect(timeLeft(3, false)).toBe("3");
    expect(timeLeft(1, true)).toBe("1½");
    expect(timeLeft(0, true)).toBe("½");
    expect(slotMarks(3, false, 3)).toBe("●●●");
    expect(slotMarks(1, true, 3)).toBe("●◐○");
    expect(slotMarks(0, true, 3)).toBe("◐○○");
    expect(slotMarks(0, false, 3)).toBe("○○○");
  });

  it("says a half in the bar's label", () => {
    const tr = englishTranslator();
    expect(tr.t("ui-slots", { left: 1, half: "yes" })).toContain("½");
    expect(tr.t("ui-slots", { left: 2, half: "no" })).not.toContain("½");
  });
});
