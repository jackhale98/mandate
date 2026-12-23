import { useEffect } from "react";
import { useGame } from "./state/gameStore";
import { Title } from "./screens/Title";
import { Game } from "./screens/Game";
import { Draft } from "./screens/Draft";
import { ErrorBanner } from "./components/ErrorBanner";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { SaveTrouble } from "./components/SaveTrouble";
import { UpdatePrompt } from "./components/UpdatePrompt";
import { Loader } from "./components/Brand";
import { ReportDialog } from "./components/report/ReportDialog";
import { QuickModeOffer, SettingsDialog } from "./components/settings/Settings";
import { Announcer } from "./components/Announcer";

export function App() {
  const screen = useGame((s) => s.screen);
  const booting = useGame((s) => s.booting);
  const tr = useGame((s) => s.tr);
  const boot = useGame((s) => s.boot);

  useEffect(() => {
    void boot();
  }, [boot]);

  return (
    <div className="app">
      <ErrorBanner />
      {booting ? (
        <main className="center">
          <Loader label={tr.has("ui-loading-engine") ? tr.t("ui-loading-engine") : "Starting the engine…"} />
        </main>
      ) : (
        <ErrorBoundary key={screen} message="ui-fault-screen" fallback="Something went wrong and this screen could not be shown. Reload to carry on from your last save.">
          {screen === "title" ? <Title /> : screen === "draft" ? <Draft /> : <Game />}
        </ErrorBoundary>
      )}
      <SaveTrouble />
      <UpdatePrompt />
      <ReportDialog />
      {/* Settings (from the title or the game's menu) and quick mode's first-run offer (DEC-088). */}
      <SettingsDialog />
      <QuickModeOffer />
      <Announcer />
    </div>
  );
}
