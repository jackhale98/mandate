import { useEffect, useState } from "react";
import { useGame } from "../state/gameStore";
import { useReport } from "../state/reportStore";
import { useSettings } from "../state/settings";
import type { RunModeDto } from "../engine/protocol/RunModeDto";
import type { WorldSizeDto } from "../engine/protocol/WorldSizeDto";
import { formatDate } from "../i18n/format";
import { buildId } from "../components/report/buildReport";
import { Loader, LogoMark } from "../components/Brand";
import type { Translator } from "../i18n/fluent";
import type { RunPlayer, RunSummary } from "../persistence/saveStore";
import { ExportRunButton, ImportRun, TransferStatus, type TransferNotice } from "../components/RunTransfer";
import { CodeStart } from "../components/card/CodeStart";
import "./front.css";

/**
 * Whether "Set up your country" starts open: closed for a person (the title page is one button), open under
 * browser automation (`navigator.webdriver`), where the browser tests take the quick start with a seed.
 */
function setupStartsOpen(): boolean {
  return typeof navigator !== "undefined" && navigator.webdriver === true;
}

/** Whose run it is, as the pocket's header says it: name, post, home (the post's word and the home come from the engine's view of the save). */
export function runWho(tr: Translator, p: RunPlayer): string {
  return [p.name, tr.t(p.roleKey), p.home].join(" · ");
}

export function Title() {
  const tr = useGame((s) => s.tr);
  const runs = useGame((s) => s.runs);
  const busy = useGame((s) => s.busy);
  const newGame = useGame((s) => s.newGame);
  const draftGame = useGame((s) => s.draftGame);
  const continueRun = useGame((s) => s.continueRun);
  const deleteRun = useGame((s) => s.deleteRun);
  const saveFormat = useGame((s) => s.saveFormat);
  /** Saved in an older format than this build reads: listed, so it can be exported or deleted, but it cannot be opened. */
  const tooOld = (r: RunSummary) => saveFormat !== null && r.meta.format_version < saveFormat;
  const newest = runs.find((r) => !tooOld(r));
  const [size, setSize] = useState<WorldSizeDto>("medium");
  const [mode, setMode] = useState<RunModeDto>("ironman");
  const [seed, setSeed] = useState("");
  // "Start with local knowledge" (DEC-091): off by default (owner), or where Settings puts it; changed here, for this career.
  const localDefault = useSettings((s) => s.localKnowledge);
  const [localChosen, setLocal] = useState<boolean | null>(null);
  const local = localChosen ?? localDefault;
  const beginCareer = useSettings((s) => s.beginCareer);
  const openSettings = useSettings((s) => s.openSettings);
  const scenarios = useGame((s) => s.scenarios);
  const [scenario, setScenario] = useState("");
  const storytellers = useGame((s) => s.storytellers);
  const [teller, setTeller] = useState<string | null>(null);
  const chosenTeller = teller ?? storytellers.find((s) => s.default)?.id ?? storytellers[0]?.id ?? null;
  const tellerDesc = storytellers.find((s) => s.id === chosenTeller)?.desc_key;
  const progress = useGame((s) => s.progress);
  const [notice, setNotice] = useState<TransferNotice | null>(null);
  const openReport = useReport((s) => s.openReport);
  const [setupOpen, setSetupOpen] = useState(setupStartsOpen);

  const opts = () => {
    const trimmed = seed.trim();
    return { size, mode, scenario: scenario === "" ? null : scenario, storyteller: chosenTeller, localKnowledge: local, ...(/^\d+$/.test(trimmed) ? { seed: trimmed } : {}) };
  };
  // Begin a career: the draft (DEC-101 §3), with what "Set up your country" holds (its defaults unless changed).
  // Begin, in the fold: straight in, in the largest town (the quick start).
  // The first career on this device asks first how to get around (DEC-088); after that, straight in.
  const start = () => {
    const o = opts();
    beginCareer(() => void newGame(o));
  };
  const startDraft = () => {
    const o = opts();
    beginCareer(() => void draftGame(o));
  };

  const hasRuns = runs.length > 0;
  // Runs saved before names were kept gain them once, read from each save (a failed one keeps its old row).
  const fillRunNames = useGame((s) => s.fillRunNames);
  const missing = runs.filter((r) => !r.player).map((r) => r.runId).join(",");
  useEffect(() => {
    if (missing) void fillRunNames();
  }, [missing, fillRunNames]);
  const newCareer = (
    <section className="card" aria-labelledby="new-run">
      <h2 id="new-run">{tr.t("ui-new-game")}</h2>
      <p className="hint">{tr.t("ui-setup-help")}</p>
      <fieldset className="field">
        <legend>{tr.t("ui-world-size")}</legend>
        <div className="segmented" role="radiogroup">
          {(["small", "medium", "large"] as const).map((s) => (
            <label key={s} className={size === s ? "seg seg-on" : "seg"}>
              <input type="radio" name="size" value={s} checked={size === s} onChange={() => setSize(s)} />
              {tr.t(`ui-size-${s}`)}
            </label>
          ))}
        </div>
      </fieldset>
      <fieldset className="field">
        <legend>{tr.t("ui-mode")}</legend>
        <div className="segmented" role="radiogroup">
          {(["ironman", "story"] as const).map((m) => (
            <label key={m} className={mode === m ? "seg seg-on" : "seg"}>
              <input type="radio" name="mode" value={m} checked={mode === m} onChange={() => setMode(m)} />
              {tr.t(`ui-mode-${m}`)}
            </label>
          ))}
        </div>
        <p className="hint">{tr.t(`ui-mode-${mode}-help`)}</p>
      </fieldset>
      {storytellers.length > 0 && (
        <fieldset className="field" data-testid="storyteller-picker">
          <legend>{tr.t("ui-storyteller")}</legend>
          <div className="segmented" role="radiogroup">
            {storytellers.map((s) => (
              <label key={s.id} className={chosenTeller === s.id ? "seg seg-on" : "seg"}>
                <input type="radio" name="storyteller" value={s.id} checked={chosenTeller === s.id} onChange={() => setTeller(s.id)} />
                {tr.t(s.name_key)}
              </label>
            ))}
          </div>
          {tellerDesc && <p className="hint">{tr.t(tellerDesc)}</p>}
        </fieldset>
      )}
      <div className="field local-knowledge" data-testid="local-knowledge">
        <label className="check">
          <input type="checkbox" checked={local} onChange={(e) => setLocal(e.target.checked)} aria-describedby="local-knowledge-help" data-testid="local-knowledge-toggle" />
          <span>{tr.t("ui-local-knowledge")}</span>
        </label>
        <p className="hint" id="local-knowledge-help">
          {tr.t("ui-local-knowledge-help")}
        </p>
      </div>
      <label className="field">
        <span>{tr.t("ui-scenario")}</span>
        <select className="input" value={scenario} onChange={(e) => setScenario(e.target.value)}>
          <option value="">{tr.t("ui-scenario-random")}</option>
          {scenarios.map((s) => (
            <option key={s.id} value={s.id}>
              {tr.t(s.name_key)}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span>{tr.t("ui-seed")}</span>
        <input
          className="input"
          inputMode="numeric"
          value={seed}
          onChange={(e) => setSeed(e.target.value)}
          placeholder="e.g. 20260"
        />
      </label>
      <button type="button" className="btn btn-block" disabled={busy} onClick={start} aria-describedby="start-help">
        {tr.t("ui-start")}
      </button>
      <p className="hint" id="start-help">
        {tr.t("ui-start-help")}
      </p>
    </section>
  );
  const runsSection = (
    <section className="card" aria-labelledby="runs">
      <h2 id="runs">{tr.t("ui-saved-runs")}</h2>
      {runs.length === 0 ? (
        <p className="muted">{tr.t("ui-no-runs")}</p>
      ) : (
        <ul className="run-list">
          {runs.map((r) => (
            <li key={r.runId} className="run" data-testid="run-row">
              <div className="run-info">
                {r.player ? (
                  <>
                    <strong data-testid="run-who">{runWho(tr, r.player)}</strong>
                    <span className="muted small">{tr.t("ui-mode-label", { mode: r.mode })}</span>
                  </>
                ) : (
                  <strong>
                    {r.name ? `${r.name} · ` : ""}
                    {tr.t("ui-mode-label", { mode: r.mode })}
                  </strong>
                )}
                {r.storyteller && <span className="muted small">{tr.t("ui-storyteller-label", { name: tr.t(r.storyteller) })}</span>}
                <span className="muted">{tr.t("ui-run-turn", { turn: r.meta.turn, date: formatDate(tr, r.meta.date) })}</span>
                {tooOld(r) && <span className="small" data-testid="run-too-old">{tr.t("ui-run-too-old")}</span>}
              </div>
              <div className="run-actions">
                {!tooOld(r) && (
                  <button type="button" className={r === newest ? "btn btn-primary" : "btn"} disabled={busy} onClick={() => void continueRun(r.runId)}>
                    {tr.t("ui-continue")}
                  </button>
                )}
                <ExportRunButton run={r} onNotice={setNotice} />
                <button
                  type="button"
                  className="btn btn-ghost"
                  disabled={busy}
                  onClick={() => {
                    if (window.confirm(tr.t("ui-delete-confirm"))) void deleteRun(r.runId);
                  }}
                >
                  {tr.t("ui-delete")}
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
      <ImportRun onNotice={setNotice} />
      <TransferStatus notice={notice} />
    </section>
  );

  return (
    <main className="title front">
      <header className="front-mast">
        <p className="front-strip">
          <span>{tr.t("ui-front-strip-free")}</span>
          <span>{tr.t("ui-front-strip-offline")}</span>
        </p>
        <div className="front-nameplate">
          <LogoMark size={56} />
          <h1 className="front-wordmark">{tr.t("app-title")}</h1>
        </div>
        <p className="front-dateline">
          <span>{tr.t("ui-front-edition")}</span>
          <span>{tr.t("ui-front-price")}</span>
        </p>
      </header>

      <section className="front-lead" aria-labelledby="front-headline">
        <p className="front-kicker">{tr.t("ui-front-kicker")}</p>
        <h2 id="front-headline">{tr.t("ui-front-headline")}</h2>
        <p className="front-deck">{tr.t("ui-front-deck")}</p>
        <button type="button" className="front-cta" disabled={busy} onClick={startDraft} data-testid="draft-start">
          {tr.t("ui-draft-start")}
        </button>
        {progress && (
          <div className="progress" role="status" aria-live="polite">
            <Loader compact decorative />
            <span>{tr.t(progress.stage)}</span>
            <progress max={1} value={progress.fraction} />
          </div>
        )}
      </section>

      {hasRuns && runsSection}
      <details className="front-setup" open={setupOpen} onToggle={(e) => setSetupOpen(e.currentTarget.open)} data-testid="setup">
        <summary>{tr.t("ui-setup")}</summary>
        {newCareer}
        {/* Someone's career card carries a world code: the same opening, here (M6 note 23). */}
        <CodeStart mode={mode} />
      </details>
      {!hasRuns && runsSection}
      <footer className="foot muted">
        <p className="fiction">{tr.t("app-fiction")}</p>
        {/* Settings (docs/design/UI.md: off the title, beside Runs and the Hall of Legacies); the title stays one button. */}
        <button type="button" className="btn btn-ghost btn-sm" onClick={() => openSettings(true)} data-testid="open-settings-title">
          {tr.t("ui-settings")}
        </button>{" "}
        <span className="small build-id" data-testid="build-id" title={tr.t("ui-build-id-hint")}>
          {tr.t("ui-build-id", { id: buildId(__APP_VERSION__) })}
        </span>{" "}
        <a className="btn btn-ghost btn-sm" href={`${import.meta.env.BASE_URL}../privacy.html`} target="_blank" rel="noopener" title={tr.t("ui-privacy-note")} data-testid="privacy-link-title">
          {tr.t("ui-privacy")}
        </a>{" "}
        {/* After a crash and a reload, testers land here: the report takes the latest saved game. */}
        <button type="button" className="btn btn-ghost btn-sm" onClick={() => openReport("title")} data-testid="report-problem-title">
          {tr.t("ui-report")}
        </button>
      </footer>
    </main>
  );
}
