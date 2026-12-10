// The Settings screen (M6; docs/design/UI.md: beside Runs and the Hall of
// Legacies off the title, and in the game's ⋯ menu) and the first-run offer
// of quick mode (DEC-088). Both are device-local presentation choices
// (./state/settings): nothing here reaches the engine or a save.
// A modal dialog: focus moves in and is kept there, Escape closes it (the
// offer: Escape keeps the default, walking), and focus goes back where it was.
import { useEffect, useId, useRef, type KeyboardEvent, type ReactNode } from "react";
import { useGame } from "../../state/gameStore";
import { MOTION_PREFS, systemReducedMotion, useSettings } from "../../state/settings";
import "./settings.css";

const FOCUSABLE = 'button:not([disabled]), input:not([disabled]), select:not([disabled]), [href], [tabindex]:not([tabindex="-1"])';

/** Keep Tab inside the dialog (the element handling the key), and run `onEscape` on Escape. */
function trapKeys(onEscape: () => void) {
  return (e: KeyboardEvent<HTMLElement>) => {
    const box = e.currentTarget;
    if (e.key === "Escape") {
      e.stopPropagation();
      e.preventDefault();
      onEscape();
      return;
    }
    if (e.key !== "Tab") return;
    const items = Array.from(box.querySelectorAll<HTMLElement>(FOCUSABLE));
    const first = items[0];
    const last = items[items.length - 1];
    if (!first || !last) return;
    if (e.shiftKey && (document.activeElement === first || !box.contains(document.activeElement))) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  };
}

/** One choice of a group: a radio with its name and a line of help. */
function Choice({ name, checked, onChange, label, help, testId }: { name: string; checked: boolean; onChange: () => void; label: string; help?: ReactNode; testId: string }) {
  const id = useId();
  return (
    <label className={checked ? "settings-choice settings-choice-on" : "settings-choice"}>
      <input type="radio" name={name} checked={checked} onChange={onChange} aria-describedby={help ? `${id}-help` : undefined} data-testid={testId} />
      <span className="settings-choice-text">
        <span className="settings-choice-name">{label}</span>
        {help && (
          <span className="hint" id={`${id}-help`}>
            {help}
          </span>
        )}
      </span>
    </label>
  );
}

/** A switch: a checkbox with its name and a line of help. */
function Toggle({ checked, onChange, label, help, testId }: { checked: boolean; onChange: (on: boolean) => void; label: string; help: string; testId: string }) {
  const id = useId();
  return (
    <div className="field settings-toggle">
      <label className={checked ? "settings-choice settings-choice-on" : "settings-choice"}>
        <input type="checkbox" checked={checked} onChange={(e) => onChange(e.target.checked)} aria-describedby={`${id}-help`} data-testid={testId} />
        <span className="settings-choice-text">
          <span className="settings-choice-name">{label}</span>
          <span className="hint" id={`${id}-help`}>
            {help}
          </span>
        </span>
      </label>
    </div>
  );
}

export function SettingsDialog() {
  const tr = useGame((s) => s.tr);
  const quick = useGame((s) => s.quickMode);
  const setQuickMode = useGame((s) => s.setQuickMode);
  const open = useSettings((s) => s.open);
  const openSettings = useSettings((s) => s.openSettings);
  const motion = useSettings((s) => s.motion);
  const setMotion = useSettings((s) => s.setMotion);
  const saver = useSettings((s) => s.batterySaver);
  const setSaver = useSettings((s) => s.setBatterySaver);
  const local = useSettings((s) => s.localKnowledge);
  const setLocal = useSettings((s) => s.setLocalKnowledge);
  const recap = useSettings((s) => s.recapAfterTurn);
  const setRecap = useSettings((s) => s.setRecapAfterTurn);
  const id = useId();
  const title = useRef<HTMLHeadingElement>(null);
  const opener = useRef<HTMLElement | null>(null);
  useEffect(() => {
    if (!open) return;
    opener.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    title.current?.focus();
    return () => {
      // Back where the player was, when that is still on the page (a menu item may have gone with its menu).
      if (opener.current?.isConnected) opener.current.focus();
    };
  }, [open]);
  if (!open) return null;
  const close = () => openSettings(false);
  return (
    <div className="modal-backdrop settings-backdrop" onKeyDown={trapKeys(close)}>
      <div className="modal settings" role="dialog" aria-modal="true" aria-labelledby={`${id}-title`} aria-describedby={`${id}-intro`} data-testid="settings">
        <div className="sheet-head">
          <h2 id={`${id}-title`} ref={title} tabIndex={-1}>
            {tr.t("ui-settings")}
          </h2>
          <button type="button" className="btn btn-ghost" onClick={close} aria-label={tr.t("ui-close")} data-testid="settings-close">
            ✕
          </button>
        </div>
        <p className="hint settings-intro" id={`${id}-intro`}>
          {tr.t("ui-settings-intro")}
        </p>
        {/* Quick mode (DEC-088, DEC-051): walking is the default. */}
        <fieldset className="field settings-group" data-testid="settings-getting-around">
          <legend>{tr.t("ui-settings-getting-around")}</legend>
          <Choice name={`${id}-mode`} checked={!quick} onChange={() => setQuickMode(false)} label={tr.t("ui-settings-walk")} help={tr.t("ui-settings-walk-help")} testId="settings-walk" />
          <Choice name={`${id}-mode`} checked={quick} onChange={() => setQuickMode(true)} label={tr.t("ui-settings-quick")} help={tr.t("ui-settings-quick-help")} testId="settings-quick" />
        </fieldset>
        {/* The night's recap (M6 "While you were away"): after a turn, or only in the paper and the Notebook. */}
        <Toggle checked={recap} onChange={setRecap} label={tr.t("ui-recap-setting")} help={tr.t("ui-recap-setting-hint")} testId="settings-recap" />
        <Toggle checked={saver} onChange={setSaver} label={tr.t("ui-settings-battery")} help={tr.t("ui-settings-battery-help")} testId="settings-battery" />
        <fieldset className="field settings-group" data-testid="settings-motion" aria-describedby={`${id}-motion-help`}>
          <legend>{tr.t("ui-settings-motion")}</legend>
          {MOTION_PREFS.map((m) => (
            <Choice
              key={m}
              name={`${id}-motion`}
              checked={motion === m}
              onChange={() => setMotion(m)}
              label={tr.t(`ui-settings-motion-${m}`)}
              help={m === "system" ? tr.t("ui-settings-motion-device", { reduced: systemReducedMotion() ? "yes" : "no" }) : undefined}
              testId={`settings-motion-${m}`}
            />
          ))}
          <p className="hint" id={`${id}-motion-help`}>
            {tr.t("ui-settings-motion-help")}
          </p>
        </fieldset>
        {/* The default of "Start with local knowledge" (DEC-091) under "Set up your country". */}
        <Toggle checked={local} onChange={setLocal} label={tr.t("ui-settings-local")} help={tr.t("ui-settings-local-help")} testId="settings-local" />
        <button type="button" className="btn btn-primary btn-block" onClick={close} data-testid="settings-done">
          {tr.t("ui-settings-done")}
        </button>
      </div>
    </div>
  );
}

/** The first-run offer (DEC-088): once, on the first career started on this device; the answer is remembered. */
export function QuickModeOffer() {
  const tr = useGame((s) => s.tr);
  const setQuickMode = useGame((s) => s.setQuickMode);
  const offer = useSettings((s) => s.offer);
  const answer = useSettings((s) => s.answerOffer);
  const id = useId();
  const walk = useRef<HTMLButtonElement>(null);
  const pending = offer !== null;
  useEffect(() => {
    if (pending) walk.current?.focus();
  }, [pending]);
  if (!pending) return null;
  const choose = (quick: boolean) => () => {
    setQuickMode(quick);
    answer();
  };
  return (
    <div className="modal-backdrop settings-backdrop" onKeyDown={trapKeys(choose(false))}>
      <div className="modal quick-offer" role="dialog" aria-modal="true" aria-labelledby={`${id}-title`} aria-describedby={`${id}-body`} data-testid="quick-offer">
        <h2 id={`${id}-title`}>{tr.t("ui-offer-title")}</h2>
        <p id={`${id}-body`}>{tr.t("ui-offer-body")}</p>
        <div className="quick-offer-choices">
          <button ref={walk} type="button" className="btn btn-primary quick-offer-choice" onClick={choose(false)} data-testid="offer-walk">
            <span>{tr.t("ui-offer-walk")}</span>
            <span className="quick-offer-help">
              {tr.t("ui-offer-walk-help")}
            </span>
          </button>
          <button type="button" className="btn quick-offer-choice" onClick={choose(true)} data-testid="offer-quick">
            <span>{tr.t("ui-offer-quick")}</span>
            <span className="quick-offer-help">
              {tr.t("ui-offer-quick-help")}
            </span>
          </button>
        </div>
      </div>
    </div>
  );
}
