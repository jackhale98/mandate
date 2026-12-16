// The night's recap opens after every turn by default, an automated browser
// included (playtest of 2026-12-15: it was off under `navigator.webdriver`,
// so a player driving one never saw it); "0" turns it off.
describe("the recap setting", () => {
  afterEach(() => {
    localStorage.clear();
    vi.unstubAllGlobals();
    vi.resetModules();
  });

  it("is on by default, under automation too", async () => {
    vi.stubGlobal("navigator", { ...navigator, webdriver: true });
    vi.resetModules();
    const { useSettings } = await import("./settings");
    expect(useSettings.getState().recapAfterTurn).toBe(true);
  });

  it("is the player's: off stays off, and is remembered", async () => {
    localStorage.setItem("mandate.recapAfterTurn", "0");
    vi.resetModules();
    const { useSettings, RECAP_KEY } = await import("./settings");
    expect(useSettings.getState().recapAfterTurn).toBe(false);
    useSettings.getState().setRecapAfterTurn(true);
    expect(localStorage.getItem(RECAP_KEY)).toBe("1");
  });
});
