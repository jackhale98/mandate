// When the running game cannot be saved (state/gameStore `saveTrouble`):
// - `failed`: a bar over the top of the screen, clear of the game's controls;
//   play goes on and every action tries again;
// - `quitting`: the player is leaving and something would be lost: they choose;
// - `elsewhere`: another tab has played this run on: this one is behind, and
//   playing it would only be thrown away (DEC-044), so it stops here.
import { useId, useRef, useState } from "react";
import { useGame } from "../state/gameStore";
import { useModalFocus } from "./modalFocus";
import { deliverFile } from "./report/deliver";

/** Hand the player the running game as a run file: it needs no room in the browser's storage. */
function CopyButton() {
  const tr = useGame((s) => s.tr);
  const runCopy = useGame((s) => s.runCopy);
  const [state, setState] = useState<"idle" | "working" | "done" | "failed">("idle");
  const onClick = async () => {
    setState("working");
    try {
      const { name, text } = await runCopy();
      setState((await deliverFile(name, text)) === "cancelled" ? "idle" : "done");
    } catch {
      setState("failed");
    }
  };
  return (
    <>
      <button type="button" className="btn" disabled={state === "working"} onClick={() => void onClick()} data-testid="save-copy">
        {tr.t("ui-save-copy")}
      </button>
      <span className="save-copy-status small" role="status">
        {state === "done" ? tr.t("ui-save-copy-done") : state === "failed" ? tr.t("ui-export-failed") : ""}
      </span>
    </>
  );
}

export function SaveTrouble() {
  const tr = useGame((s) => s.tr);
  const trouble = useGame((s) => s.saveTrouble);
  const run = useGame((s) => s.run);
  const busy = useGame((s) => s.busy);
  const retry = useGame((s) => s.retrySave);
  const quit = useGame((s) => s.quitUnsaved);
  const dismiss = useGame((s) => s.dismissSaveTrouble);
  const continueRun = useGame((s) => s.continueRun);
  const saveAndQuit = useGame((s) => s.saveAndQuit);
  const id = useId();
  const box = useRef<HTMLDivElement>(null);
  const first = useRef<HTMLButtonElement>(null);
  const modal = trouble === "quitting" || trouble === "elsewhere";
  useModalFocus(box, modal, first);
  if (!trouble || !run) return null;
  if (trouble === "failed") {
    return (
      <div className="banner banner-error" role="alert" data-testid="save-failed">
        <span>{tr.t("ui-save-failed")}</span>
        <span className="banner-actions">
          <CopyButton />
          <button type="button" className="btn btn-ghost" disabled={busy} onClick={() => void retry()} data-testid="save-retry">
            {tr.t("ui-save-retry")}
          </button>
          <button type="button" className="btn btn-ghost" onClick={dismiss}>
            {tr.t("ui-dismiss")}
          </button>
        </span>
      </div>
    );
  }
  const elsewhere = trouble === "elsewhere";
  return (
    <div
      className="modal-backdrop save-trouble-backdrop"
      onKeyDown={(e) => {
        // Behind another tab there is nothing to go back to.
        if (e.key === "Escape" && !elsewhere) dismiss();
      }}
    >
      <div ref={box} className="modal save-trouble" role="alertdialog" aria-modal="true" aria-labelledby={`${id}-title`} aria-describedby={`${id}-body`} data-testid={elsewhere ? "save-elsewhere" : "save-quitting"}>
        <h2 id={`${id}-title`}>{tr.t(elsewhere ? "ui-save-elsewhere-title" : "ui-save-quitting-title")}</h2>
        <p id={`${id}-body`}>{tr.t(elsewhere ? "ui-save-elsewhere-body" : "ui-save-quitting-body")}</p>
        <div className="save-trouble-actions">
          {elsewhere ? (
            <>
              <button ref={first} type="button" className="btn btn-primary" disabled={busy} onClick={() => void continueRun(run.runId)} data-testid="save-open-latest">
                {tr.t("ui-save-open-latest")}
              </button>
              <button type="button" className="btn" disabled={busy} onClick={() => void quit()}>
                {tr.t("ui-save-to-title")}
              </button>
            </>
          ) : (
            <>
              <button ref={first} type="button" className="btn btn-primary" disabled={busy} onClick={() => void saveAndQuit()}>
                {tr.t("ui-save-retry")}
              </button>
              <CopyButton />
              <button type="button" className="btn" onClick={dismiss}>
                {tr.t("ui-save-keep-playing")}
              </button>
              <button type="button" className="btn btn-danger" disabled={busy} onClick={() => void quit()} data-testid="save-quit-anyway">
                {tr.t("ui-save-quit-anyway")}
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
