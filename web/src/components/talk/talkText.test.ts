import { englishTranslator } from "../../i18n/englishLocale";
import { aboutText } from "./talkText";

const tr = englishTranslator();

describe("a subject's name", () => {
  it("is its own name, else its key's", () => {
    expect(aboutText(tr, "Toma Novak", "occupation-shop_steward")).toBe("Toma Novak");
    expect(aboutText(tr, "", "talk-whole-local")).toBe("The whole town");
  });

  // Small notes 6 (2026-12-08): seed 11 has two Toma Novaks; the engine names each apart by role (a key) or home.
  it("tells namesakes apart by the role the engine names, or by where they live", () => {
    expect(aboutText(tr, "Toma Novak", "talk-about-namesake", { name: "Toma Novak", role_key: "occupation-shop_steward" })).toBe("Toma Novak (Shop steward)");
    expect(aboutText(tr, "Toma Novak", "talk-about-namesake-hood", { name: "Toma Novak", hood: "Oldfield" })).toBe("Toma Novak (of Oldfield)");
  });
});
