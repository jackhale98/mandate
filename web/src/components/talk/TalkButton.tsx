// "Talk" beside someone in a list (the place panel's people, the pocket's
// People tab): starts a conversation with them (DEC-093, dialogue mode over
// their portrait). Someone elsewhere is walked to first in the default mode
// and the talk opens there (`goToPerson`, DEC-088 amended 2026-12-09); quick
// mode opens it at once, and the box says where they are. A passer-by (no id
// yet) is met as the conversation starts.
import { useGame } from "../../state/gameStore";
import { personName } from "../Knowing";

export function TalkButton({ person, slot = null, name }: { person: number | null; slot?: number | null; name: string }) {
  const tr = useGame((s) => s.tr);
  const busy = useGame((s) => s.busy);
  const goToPerson = useGame((s) => s.goToPerson);
  if (person === null && slot === null) return null;
  return (
    <button
      type="button"
      className="btn btn-sm talk-btn"
      disabled={busy}
      aria-label={tr.t("ui-talk-to", { name: personName(tr, name) })}
      onClick={() => void goToPerson(person !== null ? { type: "person", person } : { type: "ambient", slot: slot ?? 0 })}
      data-testid="talk-button"
    >
      <span aria-hidden="true">💬 </span>
      {tr.t("ui-talk")}
    </button>
  );
}
