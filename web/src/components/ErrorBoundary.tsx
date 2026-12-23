// A part of the screen that could not be drawn (a fault while rendering, or a
// chunk that did not load: offline, or replaced by an update) shows what
// happened and a way on, instead of taking the whole page with it. The game is
// saved after every action, so a reload loses nothing that was stored.
import { Component, type ReactNode } from "react";
import { useGame } from "../state/gameStore";
import { recordError, useReport } from "../state/reportStore";

interface Props {
  /** Fluent key of what could not be shown; its English, for before the engine has given its text. */
  message: string;
  fallback: string;
  /** Shown in place of a part of the page rather than all of it. */
  inline?: boolean;
  children: ReactNode;
}

function Fault({ message, fallback, inline }: Omit<Props, "children">) {
  const tr = useGame((s) => s.tr);
  const openReport = useReport((s) => s.openReport);
  const say = (key: string, english: string) => (tr.has(key) ? tr.t(key) : english);
  const Box = inline ? "div" : "main";
  return (
    <Box className={inline ? "fault fault-inline" : "fault"} role="alert" data-testid="fault">
      <p>{say(message, fallback)}</p>
      <div className="fault-actions">
        <button type="button" className="btn btn-primary" onClick={() => window.location.reload()}>
          {say("ui-reload", "Reload")}
        </button>
        <button type="button" className="btn btn-ghost" onClick={() => openReport("error")}>
          {say("ui-report", "Report a problem")}
        </button>
      </div>
    </Box>
  );
}

export class ErrorBoundary extends Component<Props, { failed: boolean }> {
  override state = { failed: false };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  override componentDidCatch(e: unknown) {
    recordError(`render: ${e instanceof Error ? e.message : String(e)}`);
  }

  override render() {
    const { children, ...fault } = this.props;
    return this.state.failed ? <Fault {...fault} /> : children;
  }
}
