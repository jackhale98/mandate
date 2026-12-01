import { fireEvent, render, screen, within } from "@testing-library/react";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import { applyMotion, POWER_NORMAL, POWER_SAVER, powerProfile, reducedMotion, useSettings } from "../../state/settings";
import { SettingsDialog } from "./Settings";

const tr = englishTranslator();

function mockReducedMotion(reduce: boolean) {
  window.matchMedia = ((query: string) => ({ matches: reduce && query.includes("prefers-reduced-motion: reduce"), media: query, addEventListener() {}, removeEventListener() {} })) as unknown as typeof window.matchMedia;
}

beforeEach(() => {
  localStorage.clear();
  mockReducedMotion(false);
  useGame.setState({ tr, quickMode: false });
  useSettings.setState({ motion: "system", batterySaver: false, localKnowledge: false, open: true, offer: null });
  applyMotion("system");
});

describe("Settings", () => {
  it("is a labelled modal dialog with focus on its title; Escape closes it", () => {
    render(<SettingsDialog />);
    const dialog = screen.getByRole("dialog", { name: tr.t("ui-settings") });
    expect(dialog.getAttribute("aria-modal")).toBe("true");
    expect(document.activeElement).toBe(within(dialog).getByRole("heading", { name: tr.t("ui-settings") }));
    fireEvent.keyDown(dialog, { key: "Escape" });
    expect(useSettings.getState().open).toBe(false);
    expect(screen.queryByTestId("settings")).toBeNull();
  });

  it("each choice is kept on this device: quick mode, the battery saver, motion, local knowledge's default", () => {
    render(<SettingsDialog />);
    expect((screen.getByTestId("settings-walk") as HTMLInputElement).checked).toBe(true);
    fireEvent.click(screen.getByTestId("settings-quick"));
    expect(useGame.getState().quickMode).toBe(true);
    expect(localStorage.getItem("mandate.quickMode")).toBe("1");
    fireEvent.click(screen.getByTestId("settings-battery"));
    expect(useSettings.getState().batterySaver).toBe(true);
    expect(localStorage.getItem("mandate.batterySaver")).toBe("1");
    fireEvent.click(screen.getByTestId("settings-local"));
    expect(localStorage.getItem("mandate.localKnowledge")).toBe("1");
    fireEvent.click(screen.getByTestId("settings-motion-reduce"));
    expect(localStorage.getItem("mandate.motion")).toBe("reduce");
    expect(document.documentElement.dataset.motion).toBe("reduce");
  });

  it("motion follows the device until overridden either way; following it leaves the stylesheets to the device", () => {
    mockReducedMotion(true);
    expect(reducedMotion()).toBe(true);
    useSettings.getState().setMotion("full");
    expect(reducedMotion()).toBe(false);
    expect(document.documentElement.dataset.motion).toBe("full");
    mockReducedMotion(false);
    useSettings.getState().setMotion("reduce");
    expect(reducedMotion()).toBe(true);
    useSettings.getState().setMotion("system");
    expect(reducedMotion()).toBe(false);
    expect(document.documentElement.dataset.motion).toBeUndefined();
  });

  it("the battery saver draws less: fewer frames, an earlier rest, fewer people out", () => {
    expect(powerProfile(false)).toEqual(POWER_NORMAL);
    const s = powerProfile(true);
    expect(s).toEqual(POWER_SAVER);
    expect(s.ambientFps).toBeLessThan(POWER_NORMAL.ambientFps);
    expect(s.maxFps).toBeGreaterThan(0);
    expect(s.idleMs).toBeLessThan(POWER_NORMAL.idleMs);
    expect(s.folkShare).toBeLessThan(POWER_NORMAL.folkShare);
  });

  it("with storage blocked, the choices still apply for the visit", () => {
    const spy = vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("blocked");
    });
    try {
      useSettings.getState().setBatterySaver(true);
      useSettings.getState().setMotion("reduce");
      expect(useSettings.getState().batterySaver).toBe(true);
      expect(reducedMotion()).toBe(true);
    } finally {
      spy.mockRestore();
    }
  });
});
