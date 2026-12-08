import type { FinanceCaseView } from "../engine/protocol/FinanceCaseView";
import { formatDate } from "../i18n/format";
import { useGame } from "../state/gameStore";
import { WhyButton } from "./why/WhyButton";

/**
 * Money missing from a town's accounts, once found (the missing money, STAGED_ARCS §8 item 7): the
 * engine's open case as its news gives it (`finance-case-<stage>`), with "Why?" on the case's latest
 * event. Shown wherever the town's budget is: the town's panel and the budget papers.
 */
export function FinanceCase({ c }: { c: FinanceCaseView }) {
  const tr = useGame((s) => s.tr);
  const date = c.stage === "inquiry" && c.reports ? c.reports : c.found;
  const text = tr.t(`finance-case-${c.stage}`, { size: c.size_pct, date: formatDate(tr, date) });
  return (
    <div className="note finance-case" data-testid="finance-case" data-stage={c.stage}>
      <strong>{tr.t("ui-finance-case")}</strong>
      <p>
        {text}
        {c.recovered && <> {tr.t("finance-case-recovered")}</>}
      </p>
      <WhyButton event={c.event} about={tr.t("ui-finance-case")} inline />
    </div>
  );
}
