import { useGame } from "../state/gameStore";
import { routeFor } from "../state/routing";
import { billName } from "./BillCard";

/**
 * Beside End turn: a vote of a body the player sits in is held before the next turn and they have declared no vote,
 * so they will be absent from it (owner, 2026-12-15: "If you don't vote you should just be absent"). The engine names
 * the votes (`PocketView.absent_votes`); "Vote now" goes to where the player votes, else to the policies tab. It never
 * blocks End turn.
 */
export function AbsentNote() {
  const tr = useGame((s) => s.tr);
  const pocket = useGame((s) => s.pocket);
  const busy = useGame((s) => s.busy);
  const visit = useGame((s) => s.visit);
  const openPocket = useGame((s) => s.openPocket);
  const votes = pocket?.absent_votes ?? [];
  const first = votes[0];
  if (!first) return null;
  const voteNow = () => {
    const to = routeFor(pocket, { action: "vote", lateNight: false, neighborhood: null })?.to;
    if (to) void visit(to.location);
    else openPocket("policies");
  };
  return (
    <div className="absent-note small" role="status" data-testid="absent-note">
      <span>{tr.t("ui-absent-note", { bill: billName(tr, { name_key: first.title_key, name_args: first.args }), more: votes.length - 1 })}</span>
      <button type="button" className="btn btn-sm" disabled={busy} onClick={voteNow} data-testid="absent-vote-now">
        {tr.t("ui-absent-vote-now")}
      </button>
    </div>
  );
}
