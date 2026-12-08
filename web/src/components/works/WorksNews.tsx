// Works in the streets (DEC-099 §4; M6 checklist, "Works you can see, rest"):
// Today's rows for works of the player's patch whose news is recent
// (`PocketView.works`): approved, begun, stalled, resumed, opened or given up,
// with "See it" (walk in the street to its site, as a fault's "See it" walks
// to its streets) and "Why?" (its event). Everything shown is the engine's:
// which works, their order, the line and the stage; the UI words nothing
// itself and counts nothing.
import { useState } from "react";
import type { WorksNewsView } from "../../engine/protocol/WorksNewsView";
import { useGame } from "../../state/gameStore";
import { capital } from "../DecisionSheet";
import { Row, RowList, Section, shortDate } from "../notebook/rows";
import { WhyButton } from "../why/WhyButton";

/** A row's mark by what happened (decorative). */
const MARK: Record<string, string> = {
  approved: "📋",
  began: "🏗️",
  resumed: "🏗️",
  opened: "🎉",
  stalled: "🚧",
  abandoned: "🚧",
};

/** One works: its news, its stage now (and the player's hand), "See it"; opened, "Why?". */
export function WorksRow({ w }: { w: WorksNewsView }) {
  const tr = useGame((s) => s.tr);
  const busy = useGame((s) => s.busy);
  const seeWorks = useGame((s) => s.seeWorks);
  const [open, setOpen] = useState(false);
  const title = capital(tr.event(w.text.key, w.text.args));
  const kind = tr.t(w.kind_key);
  const hood = w.text.args.hood ?? "";
  const stage = tr.t(`ui-works-stage-${w.stage}`, { progress: w.progress });
  const sub = [stage, w.mine ? tr.t(`ui-works-mine-${w.mine}`) : null].filter(Boolean).join(" · ");
  const see = w.see && !w.here ? w.see.location : null;
  const go = () => see && void seeWorks(see, w.id);
  const seeButton = (inRow: boolean) =>
    see && (
      <button
        type="button"
        className={inRow ? "btn btn-sm btn-primary rw-go" : "btn btn-sm"}
        tabIndex={inRow ? -1 : undefined}
        disabled={busy}
        aria-label={tr.t("ui-works-see-label", { kind, hood })}
        onClick={go}
        data-testid={inRow ? `works-see-${w.id}` : `works-see-open-${w.id}`}
      >
        <span aria-hidden="true">👀 </span>
        {tr.t("ui-works-see")}
      </button>
    );
  return (
    <Row
      mark={MARK[w.news] ?? "🏗️"}
      title={title}
      sub={sub}
      open={open}
      onToggle={() => setOpen(!open)}
      end={see ? seeButton(true) : <span className="rw-when">{shortDate(tr, w.date)}</span>}
      li={{ "data-testid": `works-${w.id}`, "data-news": w.news, "data-stage": w.stage, "data-mine": w.mine ?? "" }}
      mainTestId={`works-open-${w.id}`}
    >
      <p className="small muted">{shortDate(tr, w.date)}</p>
      <div className="bill-actions">
        {seeButton(false)} <WhyButton event={w.event} about={title} />
      </div>
    </Row>
  );
}

/** Today's "In the streets": the engine's list, as it orders it. */
export function WorksNews({ works }: { works: readonly WorksNewsView[] | undefined }) {
  const tr = useGame((s) => s.tr);
  if (!works || works.length === 0) return null;
  return (
    <Section id="today-works" title={tr.t("ui-works-news")} testId="pocket-works">
      <RowList testId="pocket-works-list">
        {works.map((w) => (
          <WorksRow key={w.id} w={w} />
        ))}
      </RowList>
    </Section>
  );
}
