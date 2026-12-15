// Secrets (E9; ENGAGEMENT §5.4): what the player can do with a secret they
// hold, under the Town tab's talk and at the records. Dig into it (a slot
// where digging is done, at the engine's odds: the chance shown is the
// chance rolled) or tip off the press (a conversation with a reporter at the
// paper, routed there by the engine). Presentation only: the engine says
// what can be done, at what odds and with whom; this words it and sends the
// command (a tip opens the conversation with the reporter, at its choice).
import { useEffect } from "react";
import type { CommandDto } from "../../engine/protocol/CommandDto";
import type { SecretEntryView } from "../../engine/protocol/SecretEntryView";
import { placeName } from "../../places/labels";
import { useGame } from "../../state/gameStore";
import { goFirst } from "../../state/routing";
import { useTalkFocus } from "../talk/focus";
import { itemFacts, itemTitle, type NotebookItem } from "./notebookModel";

const dig = (hidden: number): CommandDto => ({ type: "act", action: { type: "investigate", hidden }, late_night: false });

/** The buttons of a secret's row: dig (or walk to where it is done first), tip, or that it is out. */
export function SecretActions({ s, subject }: { s: SecretEntryView; subject: string }) {
  const tr = useGame((st) => st.tr);
  const busy = useGame((st) => st.busy);
  const perform = useGame((st) => st.perform);
  const goToPerson = useGame((st) => st.goToPerson);
  const loadNotebook = useGame((st) => st.loadNotebook);
  const visit = useGame((st) => st.visit);
  const quick = useGame((st) => st.quickMode);
  const pocket = useGame((st) => st.pocket);
  const office = useGame((st) => st.office);
  if (s.out)
    return (
      <p className="muted small" data-testid="secret-out">
        {tr.t("ui-secret-out")}
      </p>
    );
  const cmd = dig(s.hidden);
  const talk = s.tip_talk;
  const tip = async () => {
    if (!talk || talk.person.id === null) return;
    // The reporter at the paper, at the tip's choice: gone to first (free), as an agenda verb's talk is.
    useTalkFocus.getState().setTopic(talk.topic);
    await goToPerson({ type: "person", person: talk.person.id }, { at: talk.here ? null : talk.to.location });
  };
  const there = s.dig !== null ? goFirst(pocket, office, quick, cmd) : null;
  return (
    <div className="bill-actions" data-testid="secret-actions">
      {s.dig !== null &&
        (there ? (
          <button
            type="button"
            className="btn btn-sm btn-primary"
            disabled={busy}
            data-testid={`secret-dig-go-${s.hidden}`}
            aria-label={tr.t("ui-walk-to-label", { place: placeName(tr, there), what: tr.t("action-investigate") })}
            onClick={() => void visit(there.location)}
          >
            <span aria-hidden="true">🚶 </span>
            {tr.t("ui-walk-to", { place: placeName(tr, there) })}
          </button>
        ) : (
          <button type="button" className="btn btn-sm btn-primary" disabled={busy} data-testid={`secret-dig-${s.hidden}`} title={tr.t("ui-secret-dig-title", { odds: s.dig })} onClick={() => void perform(cmd).then(() => loadNotebook())}>
            {tr.t("ui-secret-dig", { odds: s.dig })}
          </button>
        ))}
      {s.tip !== null && (
        <button type="button" className="btn btn-sm btn-ghost" disabled={busy || !talk || talk.person.id === null} data-testid={`secret-tip-${s.hidden}`} title={tr.t("ui-secret-tip-title", { exposed: s.tip, subject })} onClick={() => void tip()}>
          {tr.t("ui-secret-tip")}
        </button>
      )}
      {s.tip !== null && <p className="muted small">{tr.t("ui-secret-tip-title", { exposed: s.tip, subject })}</p>}
    </div>
  );
}

/** Digging at the records (the place panel where `investigate` is offered): each secret a dig could raise, with the engine's odds. */
export function DigHere() {
  const tr = useGame((s) => s.tr);
  const busy = useGame((s) => s.busy);
  const notebook = useGame((s) => s.notebook);
  const loadNotebook = useGame((s) => s.loadNotebook);
  const perform = useGame((s) => s.perform);
  useEffect(() => {
    if (!notebook) void loadNotebook();
  }, [notebook, loadNotebook]);
  const items: NotebookItem[] = (notebook?.sections ?? []).flatMap((sec) =>
    sec.entries
      .filter((e) => e.secret && e.secret.dig !== null)
      .map((e) => ({ key: JSON.stringify(e.subject), subject: e.subject, level: e.level, titleKey: e.title_key, args: e.args, entry: e, lead: e.lead, isNew: false })),
  );
  return (
    <section className="card" data-testid="place-dig" aria-labelledby="place-dig-title">
      <h2 id="place-dig-title">{tr.t("ui-secret-dig-here")}</h2>
      <p className="hint">{tr.t("ui-secret-dig-help")}</p>
      {items.length === 0 ? (
        <p className="muted small">{tr.t("ui-secret-dig-none")}</p>
      ) : (
        <ul className="plain-list">
          {items.map((i) => {
            const s = i.entry?.secret;
            if (!s || s.dig === null) return null;
            return (
              <li key={i.key} data-testid="place-dig-item">
                <p className="small">
                  <strong>{itemTitle(tr, i)}</strong>
                </p>
                {itemFacts(tr, i).map((f) => (
                  <p key={f} className="muted small">
                    {f}
                  </p>
                ))}
                <button type="button" className="btn btn-sm btn-primary" disabled={busy} data-testid={`secret-dig-${s.hidden}`} title={tr.t("ui-secret-dig-title", { odds: s.dig })} onClick={() => void perform(dig(s.hidden)).then(() => loadNotebook())}>
                  {tr.t("ui-secret-dig", { odds: s.dig })}
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
