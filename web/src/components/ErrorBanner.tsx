import { engineFailed } from "../engine/client";
import { useGame } from "../state/gameStore";
import { useReport } from "../state/reportStore";

export function ErrorBanner() {
  const error = useGame((s) => s.error);
  const clear = useGame((s) => s.clearError);
  const tr = useGame((s) => s.tr);
  const openReport = useReport((s) => s.openReport);
  if (!error) return null;
  // A stopped engine answers nothing more: say so, and offer the one way on.
  const stopped = engineFailed();
  return (
    <div className="banner banner-error" role="alert">
      <span>{!stopped ? error : tr.has("ui-engine-stopped") ? tr.t("ui-engine-stopped") : "The game engine stopped. Reload to carry on from your last save."}</span>
      <span className="banner-actions">
        {/* The error is kept for the report (state/reportStore). */}
        <button type="button" className="btn btn-ghost" onClick={() => openReport("error")} data-testid="report-from-error">
          {tr.t("ui-report")}
        </button>
        {stopped && (
          <button type="button" className="btn" onClick={() => window.location.reload()}>
            {tr.has("ui-reload") ? tr.t("ui-reload") : "Reload"}
          </button>
        )}
        <button type="button" className="btn btn-ghost" onClick={clear}>
          {tr.t("ui-dismiss")}
        </button>
      </span>
    </div>
  );
}
