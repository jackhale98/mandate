import { useState } from "react";
import type { ActionDto } from "../engine/protocol/ActionDto";
import type { CommandDto } from "../engine/protocol/CommandDto";
import { oneTap, useGame } from "../state/gameStore";
import { routeFor } from "../state/routing";
import { formatMoney } from "../i18n/format";
import { placeName } from "../places/labels";
import { WorryPicker, useCanvassPreview } from "./talk/WorryPicker";
import { ActionResult, useActionResult } from "./ActionResult";
import { billName } from "./BillCard";

// Lobbying is a conversation (M6 note 29): talk to the member (the whip's list, their sheet), not a form.
// So are fundraising, the press, the bribe and the leak (DEC-114, B5): ./talk/VerbTalk.
// The town hall meeting and a campaign speech open a scene as their result (EXCHANGE_SCENES §17): `CommandDto::Scene`.
export type FormAction = "canvass" | "town_hall" | "speech" | "rest" | "advertise" | "dip_funds";

/**
 * One action with its choices, cost, and risks (DEC-073). Choosing it
 * auto-routes the player to where it is done (DEC-079); `hood` fixes the
 * neighbourhood when the form sits in a place panel.
 */
export function ActionForm({ action, hood: fixedHood, showRoute = false }: { action: FormAction; hood?: number | null; showRoute?: boolean }) {
  const tr = useGame((s) => s.tr);
  const busy = useGame((s) => s.busy);
  const o = useGame((s) => s.office);
  const pocket = useGame((s) => s.pocket);
  const perform = useGame((s) => s.perform);
  const visit = useGame((s) => s.visit);
  const quick = useGame((s) => s.quickMode);
  const [hoodSel, setHood] = useState<number | null>(null);
  const [bill, setBill] = useState<number | null>(null);
  // Canvassing on a worry (DEC-091): the worries and their match come from the engine's preview.
  const [issue, setIssue] = useState<string | null>(null);
  const [landed, setLanded] = useState<{ fit: string; nameKey: string } | null>(null);
  // Done: the outcome shows here and the button is spent until the choice changes.
  const { result, run, reset } = useActionResult();
  const canvassHood = action === "canvass" ? (fixedHood ?? hoodSel ?? o?.town.neighborhoods[0]?.id ?? null) : null;
  const canvass = useCanvassPreview(canvassHood);
  if (!o || !pocket) return null;
  const shady = o.player.shady.find((x) => x.action === action);
  const p = o.player;
  const hood = fixedHood ?? hoodSel ?? o.town.neighborhoods[0]?.id ?? 0;
  const live = o.bills.filter((b) => b.status === "under_consideration" || b.status === "enacted" || b.status === "in_effect");
  const cost = p.action_costs.find((c) => c.action === action) ?? { action, slots: 1, health: 0 };
  const hoodScoped = action === "canvass" || action === "town_hall" || action === "speech";
  const route = routeFor(pocket, { action, lateNight: false, neighborhood: hoodScoped ? hood : null });

  let act: ActionDto | null = null;
  let scene: CommandDto | null = null;
  switch (action) {
    case "canvass":
      act = issue ? { type: "canvass", neighborhood: hood, issue } : { type: "canvass", neighborhood: hood };
      break;
    case "town_hall":
      scene = { type: "scene", verb: bill === null ? { type: "town_hall", neighborhood: hood } : { type: "town_hall", neighborhood: hood, policy: bill } };
      break;
    case "speech":
      scene = { type: "scene", verb: { type: "speech", neighborhood: hood } };
      break;
    case "rest":
      act = { type: "rest" };
      break;
    case "advertise":
      act = { type: "advertise" };
      break;
    case "dip_funds":
      act = { type: action };
      break;
  }
  const cmd: CommandDto | null = scene ?? (act ? { type: "act", action: act, late_night: false } : null);
  // Walking first (DEC-088, amended 2026-12-09): away from where it is done, the default mode points there ("Go to …")
  // and the action is taken there; rest, advertising and dipping into funds stay one tap anywhere, as quick mode's form.
  const goFirst = !quick && route?.to && !route.here && cmd !== null && !oneTap(cmd) ? route.to : null;
  const enough = (action === "advertise" ? p.ads_left > 0 && p.money >= p.ad_cost : p.slots_left >= cost.slots) && !shady?.unavailable_key;

  return (
    <div className="action-form" data-testid={`form-${action}`}>
      {hoodScoped && fixedHood == null && (
        <label className="field">
          <span>{tr.t("ui-neighbourhood")}</span>
          <select
            className="input"
            value={hood}
            onChange={(e) => {
              setHood(Number(e.target.value));
              reset();
            }}
          >
            {o.town.neighborhoods.map((h) => (
              <option key={h.id} value={h.id}>
                {h.name}
              </option>
            ))}
          </select>
        </label>
      )}
      {action === "canvass" && (
        <WorryPicker
          view={canvass}
          issue={issue}
          onChange={(i) => {
            setIssue(i);
            reset();
          }}
        />
      )}
      {action === "town_hall" && (
        <label className="field">
          <span>{tr.t("ui-about-bill")}</span>
          <select
            className="input"
            value={bill ?? ""}
            onChange={(e) => {
              setBill(e.target.value === "" ? null : Number(e.target.value));
              reset();
            }}
          >
            <option value="">{tr.t("ui-none")}</option>
            {live.map((b) => (
              <option key={b.id} value={b.id}>
                {billName(tr, b)}
              </option>
            ))}
          </select>
        </label>
      )}
      {/* Every option shows what it costs and what it risks before you commit (DEC-073). */}
      <p className="tradeoff" data-testid="tradeoff">
        {action === "advertise" ? (
          tr.t("tradeoff-advertise", { cost: formatMoney(p.ad_cost) })
        ) : (
          <>
            {tr.t("ui-cost-line", { slots: cost.slots, health: Math.max(0, cost.health) })} {tr.t(`tradeoff-${action.replace(/_/g, "-")}`)}
          </>
        )}
      </p>
      {/* DEC-073: the chance it comes out, before you commit (a coarse band). */}
      {shady && (
        <p className="tradeoff risk-line" data-testid="risk-line">
          {shady.money > 0 && <>{tr.t("ui-shady-pays", { amount: formatMoney(shady.money) })} </>}
          {shady.money < 0 && <>{tr.t("ui-shady-costs", { amount: formatMoney(-shady.money) })} </>}
          {shady.health > 0 && <>{tr.t("ui-shady-heals", { n: Math.round(shady.health) })} </>}
          <strong>{tr.t("ui-risk-exposure", { risk: tr.t(`risk-${shady.risk}`), severity: tr.t(`severity-${shady.severity}`) })}</strong>
          {shady.unavailable_key && <span className="muted"> {tr.t(shady.unavailable_key)}</span>}
        </p>
      )}
      {showRoute && route?.to && (
        <p className="route small" data-testid="route">
          {route.here ? tr.t("ui-route-here") : tr.t(goFirst ? "ui-route-go" : "ui-route-to", { place: placeName(tr, route.to) })}
        </p>
      )}
      {result && <ActionResult text={result} />}
      {landed && (
        <p className="canvass-landed" role="status" data-testid="canvass-landed">
          {tr.t(`ui-canvass-landed-${landed.fit}`, { issue: tr.t(landed.nameKey) })}
        </p>
      )}
      {goFirst ? (
        <button
          type="button"
          className="btn btn-primary btn-block"
          disabled={busy}
          aria-label={tr.t("ui-walk-to-label", { place: placeName(tr, goFirst), what: tr.t(`action-${action.replace(/_/g, "-")}`).toLowerCase() })}
          onClick={() => void visit(goFirst.location)}
          data-testid="action-go-to"
        >
          <span aria-hidden="true">🚶 </span>
          {tr.t("ui-walk-to", { place: placeName(tr, goFirst) })}
        </button>
      ) : (
      <button
        type="button"
        className="btn btn-primary btn-block"
        disabled={busy || !enough || !cmd || result !== null}
        data-testid="action-do"
        onClick={() => {
          if (!cmd) return;
          const worry = canvass?.worries.find((w) => w.id === issue) ?? null;
          setLanded(null);
          let fit: string | undefined;
          void run(
            perform(cmd).then(() => {
              // How the worry went down on the doorsteps (the engine's word for it, in the outcome).
              const t = useGame.getState().toast;
              fit = t?.key === "outcome-canvass" ? t.args.fit : undefined;
            }),
          ).then((done) => {
            if (done && worry && fit) setLanded({ fit, nameKey: worry.name_key });
          });
        }}
      >
        {result !== null ? tr.t("ui-action-spent") : action === "advertise" ? tr.t("ui-buy-ads", { cost: formatMoney(p.ad_cost), left: p.ads_left }) : route?.here ? tr.t("ui-do-here") : tr.t("ui-do")}
      </button>
      )}
    </div>
  );
}

/** The agenda kinds, in the order the pocket lists them: forms, and the verbs had in conversation (./talk/VerbTalk). */
export const AGENDA: string[] = ["canvass", "town_hall", "speech", "press", "fundraise", "rest", "advertise", "take_bribe", "dip_funds", "leak_file"];
