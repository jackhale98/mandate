/// <reference types="node" />
// A former officeholder's sheet (M6 note 16; INDUSTRIES I9), against the
// engine's view (fixtures/pocket/character-former.json, written by
// crates/mandate-wasm/tests/last_post.rs): "Former <post word>, N years"
// once the player knows them well, and where they work; nothing of the post
// below "known" (the engine leaves it out).
import { render, screen } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { CharacterView } from "../engine/protocol/CharacterView";
import { englishTranslator } from "../i18n/englishLocale";
import { useGame } from "../state/gameStore";
import { CharacterSheet } from "./CharacterSheet";

const fixture = JSON.parse(
  readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), "fixtures/pocket/character-former.json"), "utf8"),
) as CharacterView;

function show(character: CharacterView) {
  useGame.setState({
    tr: englishTranslator(),
    busy: false,
    campaign: null,
    character,
    openCharacter: vi.fn(() => Promise.resolve()),
    visit: vi.fn(() => Promise.resolve()),
  });
  render(<CharacterSheet />);
}

describe("a former officeholder's sheet", () => {
  it("says the post they held and for how long, and where they work", () => {
    show(fixture);
    const last = fixture.last_post;
    expect(last).toBeDefined();
    const former = screen.getByTestId("character-former").textContent ?? "";
    const word = englishTranslator().t(last?.post.role_key ?? "");
    expect(former.startsWith(`Former ${word}, `)).toBe(true);
    const years = last?.years_in_office ?? 0;
    expect(former).toContain(years === 0 ? "under a year" : years === 1 ? "one year" : `${years} years`);
    const sheet = screen.getByTestId("character-sheet");
    expect(sheet.textContent).not.toContain("⟦");
    expect(sheet.textContent).not.toMatch(/\{\s*\$/);
    if (fixture.trade_at) {
      expect(screen.getByTestId("character-trade-at").textContent).toMatch(/^(Works at |Laid off when ).+\.$/);
    }
  });

  it("reads the years in plain words, and a closed workplace as laid off", () => {
    const post = { ...(fixture.last_post as NonNullable<CharacterView["last_post"]>).post, role_key: "role-councillor" };
    show({
      ...fixture,
      last_post: { post, years_in_office: 8, ended: fixture.last_post?.ended ?? { day_number: 0, year: 2030, month: 1, day: 1 } },
      trade_at: { key: "sheet-trade-laid-off", args: { place_key: "talk-place-clinic" } },
    } as CharacterView);
    expect(screen.getByTestId("character-former").textContent).toBe("Former Councillor, 8 years.");
    expect(screen.getByTestId("character-trade-at").textContent).toBe("Laid off when the clinic closed.");
  });

  it("says nothing of a post when the engine leaves it out (not known well)", () => {
    const rest = { ...fixture };
    delete rest.last_post;
    delete rest.trade_at;
    show(rest);
    expect(screen.queryByTestId("character-former")).toBeNull();
    expect(screen.queryByTestId("character-trade-at")).toBeNull();
  });
});
