/// <reference types="node" />
// Works in the streets (DEC-099 §4): Today's rows render the engine's view
// (fixtures/pocket/works.json: Today the turn a flood wall the player pushed
// opened, written by crates/mandate-wasm/tests/works_news.rs) in Fluent, with
// "See it" walking to the works' site and "Why?" on its event.
import { fireEvent, render, screen, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { WorksNewsView } from "../../engine/protocol/WorksNewsView";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import { WorksNews } from "./WorksNews";

const works = JSON.parse(readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), "../fixtures/pocket/works.json"), "utf8")) as WorksNewsView[];

describe("works in the streets", () => {
  const seeWorks = vi.fn(async () => {});
  beforeEach(() => {
    seeWorks.mockClear();
    useGame.setState({ tr: englishTranslator(), busy: false, seeWorks });
  });

  it("names the opening in words, with the stage and the player's hand", () => {
    const w = works.find((x) => x.news === "opened");
    if (!w) throw new Error("no opening in the fixture");
    render(<WorksNews works={works} />);
    const section = screen.getByTestId("pocket-works");
    expect(section.textContent).not.toContain("⟦");
    const tr = englishTranslator();
    expect(within(section).getByRole("heading").textContent).toBe(tr.t("ui-works-news"));
    const row = within(section).getByTestId(`works-${w.id}`);
    expect(row.getAttribute("data-news")).toBe("opened");
    expect(row.getAttribute("data-mine")).toBe("sponsored");
    const line = tr.event(w.text.key, w.text.args);
    expect(row.textContent).toContain(line.slice(1));
    expect(line).toMatch(/flood wall/);
    expect(row.textContent).toContain(tr.t("ui-works-stage-open"));
    expect(row.textContent).toContain(tr.t("ui-works-mine-sponsored"));
  });

  it("See it walks to the works' site on its streets", () => {
    const w = works[0];
    if (!w?.see) throw new Error("no works to see in the fixture");
    render(<WorksNews works={[w]} />);
    fireEvent.click(screen.getByTestId(`works-see-${w.id}`));
    expect(seeWorks).toHaveBeenCalledWith(w.see.location, w.id);
    // Opened, the row has See it and Why? too.
    fireEvent.click(screen.getByTestId(`works-open-${w.id}`));
    expect(screen.getByTestId(`works-see-open-${w.id}`)).toBeTruthy();
    expect(screen.getByTestId("why-button")).toBeTruthy();
  });

  it("says nothing to see when the player is there, and each stage in words", () => {
    const w = works[0];
    if (!w) throw new Error("no works in the fixture");
    const tr = englishTranslator();
    render(<WorksNews works={[{ ...w, here: true }]} />);
    expect(screen.queryByTestId(`works-see-${w.id}`)).toBeNull();
    for (const stage of ["approved", "building", "open", "ageing", "stalled", "abandoned"]) expect(tr.t(`ui-works-stage-${stage}`, { progress: 40 })).not.toContain("⟦");
    for (const news of ["approved", "began", "stalled", "stalled-funding", "stalled-law", "stalled-contractor", "resumed", "opened", "abandoned"]) {
      expect(tr.event(`event-works-${news}`, w.text.args)).not.toContain("⟦");
    }
  });

  it("is absent with no works news", () => {
    const { container } = render(<WorksNews works={[]} />);
    expect(container.textContent).toBe("");
  });
});
