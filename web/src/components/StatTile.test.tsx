// A delta's arrow is its direction and its colour whether that is good
// (playtest fixes 1, bug 6: "▼ +0.7%" on rising unemployment).
import { render } from "@testing-library/react";
import { StatTile, signedDelta } from "./StatTile";

const pct = (v: number) => `${(v * 100).toFixed(1)}%`;

describe("StatTile delta", () => {
  it("points up on a rise that is bad, in the bad colour", () => {
    const { container } = render(<StatTile label="Unemployment" value="6.1%" delta={signedDelta(0.007, false, pct)} />);
    const d = container.querySelector(".stat-delta");
    expect(d?.textContent).toBe("▲ +0.7%");
    expect(d?.classList.contains("delta-bad")).toBe(true);
  });

  it("points down on a fall that is good, in the good colour", () => {
    const { container } = render(<StatTile label="Unemployment" value="5.1%" delta={signedDelta(-0.007, false, pct)} />);
    const d = container.querySelector(".stat-delta");
    expect(d?.textContent).toBe("▼ −0.7%");
    expect(d?.classList.contains("delta-good")).toBe(true);
  });

  it("keeps the arrow on a change that is neither good nor bad", () => {
    const { container } = render(<StatTile label="Inflation" value="2.0%" delta={signedDelta(0.003, null, pct)} />);
    const d = container.querySelector(".stat-delta");
    expect(d?.textContent).toBe("▲ +0.3%");
    expect(d?.classList.contains("delta-good") || d?.classList.contains("delta-bad")).toBe(false);
  });

  it("shows no arrow when nothing moved", () => {
    const { container } = render(<StatTile label="Unemployment" value="5.0%" delta={signedDelta(0, false, pct)} />);
    expect(container.querySelector(".stat-delta")?.textContent).toBe("• ±0.0%");
  });
});
