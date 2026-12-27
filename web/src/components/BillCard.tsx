import { Fragment, useState } from "react";
import type { BillView } from "../engine/protocol/BillView";
import type { ClaimView } from "../engine/protocol/ClaimView";
import type { ClauseDto } from "../engine/protocol/ClauseDto";
import type { CostView } from "../engine/protocol/CostView";
import type { ImpactLine } from "../engine/protocol/ImpactLine";
import type { ImpactView } from "../engine/protocol/ImpactView";
import type { ParamValue } from "../engine/protocol/ParamValue";
import type { SupportNeedView } from "../engine/protocol/SupportNeedView";
import type { SupportView } from "../engine/protocol/SupportView";
import type { TemplateView } from "../engine/protocol/TemplateView";
import type { TownView } from "../engine/protocol/TownView";
import type { PlaceRef } from "../engine/protocol/PlaceRef";
import { useGame } from "../state/gameStore";
import type { Translator } from "../i18n/fluent";
import { formatDate, formatExpected, formatMoney, formatWhole } from "../i18n/format";
import { ParamSliders } from "./ParamSliders";
import { TradeOffs } from "./TradeOffs";
import { personName } from "./Knowing";
import { signerText } from "./posts";
import { WhyButton } from "./why/WhyButton";
import { useProposal } from "./proposal/proposalStore";
import { useImpactSheet } from "./impact/impactSheetStore";
import { HORIZON_KEYS } from "./impact/impactModel";
import type { CommandDto } from "../engine/protocol/CommandDto";
import { goFirst } from "../state/routing";
import { placeName } from "../places/labels";

/**
 * The forecast counts the player's seat absent until they declare a vote (owner, 2026-12-15), and says so, with what
 * the body's rule is taken of (the engine's `counts`: the votes cast, or all its seats).
 */
export function ForecastAbsent({ bill }: { bill: BillView }) {
  const tr = useGame((s) => s.tr);
  if (bill.signer_absent) {
    // The player holds the office that signs it and has neither signed nor vetoed (owner, 2026-12-16): by the day it
    // goes on by the constitution's rule for an unsigned bill (`becomes_law` | `pocket_veto`).
    return (
      <p className="hint" data-testid="signer-absent">
        {tr.t(`ui-signer-absent-${bill.signer_absent}`)}
      </p>
    );
  }
  if (!bill.player_absent) return null;
  return (
    <p className="hint" data-testid="forecast-absent">
      {tr.t(`ui-forecast-absent-${bill.counts}`, { needed: bill.needed, seats: bill.seats })}
    </p>
  );
}

/** Where a bill stands, in words: one voted through waits for its signature, no longer for a vote. */
export function statusText(tr: Translator, b: { status: string; awaiting_signature?: boolean | undefined }): string {
  return tr.t(b.awaiting_signature ? "status-awaiting_signature" : `status-${b.status}`);
}

/** Signed −1..1 score shown as −100..+100 with a text label (never colour alone, DEC-051). */
export function SupportBars({ s }: { s: SupportView }) {
  const tr = useGame((st) => st.tr);
  // Who supports it is learned (DEC-091): below "known" only its band.
  if (s.overall === null) {
    return (
      <p className="small" data-testid="support-band">
        {tr.t(`support-band-${s.band}`)} ·{" "}
        <span className="muted">{tr.t("knowledge-support-unknown")}</span>
      </p>
    );
  }
  const rows: [string, number][] = (
    [
      ["ui-support-overall", s.overall],
      ["ui-support-low", s.low],
      ["ui-support-middle", s.middle],
      ["ui-support-high", s.high],
    ] as [string, number | null][]
  ).filter((r): r is [string, number] => r[1] !== null);
  return (
    <>
      <ul className="diverge">
        {rows.map(([k, v]) => {
          const pct = Math.round(v * 100);
          return (
            <li key={k}>
              <span>{tr.t(k)}</span>
              <span className="dv-track" aria-hidden="true">
                <span
                  className={pct >= 0 ? "dv-fill dv-pos" : "dv-fill dv-neg"}
                  style={
                    pct >= 0
                      ? { left: "50%", width: `${pct / 2}%` }
                      : { right: "50%", width: `${-pct / 2}%` }
                  }
                />
              </span>
              <span className="num">{pct > 0 ? `+${pct}` : pct}</span>
            </li>
          );
        })}
      </ul>
      <p className="small muted" data-testid="support-scale">
        {tr.t("ui-support-scale")}
      </p>
      <NeedLine n={s.need} />
    </>
  );
}

/**
 * The need part of support (M6_ENGINE_CONTRACTS §2.22): how much the place needs what the policy answers, in the
 * engine's line; its figures only where the player knows the support in detail.
 */
export function NeedLine({ n }: { n: SupportNeedView | null | undefined }) {
  const tr = useGame((st) => st.tr);
  if (!n) return null;
  const concern = n.concern_key ? tr.t(n.concern_key) : "";
  return (
    <p className={`small need need-${n.band}`} data-testid="support-need" data-band={n.band} data-waste={n.waste ? "true" : "false"}>
      {tr.t(n.key, { concern })}
      {n.level !== null && n.factor !== null && (
        <span className="muted"> {tr.t("ui-need-figure", { level: Math.round(n.level * 100), factor: n.factor.toFixed(2) })}</span>
      )}
    </p>
  );
}

/** A size as the locale writes it. The engine has already rounded it; nothing is computed here. */
/**
 * A bill's name: a family bill's key takes its slots (`name_args`: "Clean air at { $plant }"), so no view shows
 * a raw variable (playtest fixes 1, bug 2); it starts with a capital, as a family's name is a phrase.
 */
export function billName(tr: Translator, b: { name_key: string; name_args?: Record<string, string> | null | undefined }): string {
  const args = b.name_args ?? {};
  if (Object.keys(args).length === 0) return tr.t(b.name_key);
  const s = tr.event(b.name_key, args);
  return s.charAt(0).toUpperCase() + s.slice(1);
}

export function impactSize(v: number | null, unit: string): string {
  if (v === null) return "";
  if (unit === "money") return formatMoney(v);
  if (unit === "count") return formatWhole(v);
  return new Intl.NumberFormat("en", { maximumSignificantDigits: 2 }).format(v);
}

export function impactLine(
  tr: ReturnType<typeof useGame.getState>["tr"],
  l: ImpactLine,
): string {
  return tr.event(l.key, {
    ...l.args,
    form: l.form,
    lo: impactSize(l.lo, l.unit),
    hi: impactSize(l.hi, l.unit),
  });
}

/** A bill's yearly cost and how it is paid, in the engine's sentences (the figures formatted here, never computed). */
export function costText(
  tr: ReturnType<typeof useGame.getState>["tr"],
  c: CostView,
): string {
  const cost = tr.t(c.key, { amount: formatMoney(c.yearly), share: c.budget_pct });
  if (!c.paid_key) return cost;
  return `${cost} ${tr.t(c.paid_key, { funded: c.funded_later_pct, borrowed: c.borrowed_pct })}`;
}

/** This year's budget against the bill (DEC-115), in the engine's sentences; null when the bill asks nothing of it. */
export function roomText(
  tr: ReturnType<typeof useGame.getState>["tr"],
  c: CostView,
): string | null {
  const r = c.room;
  if (!r) return null;
  const room = tr.t(r.key, {
    funded: r.funded_pct,
    part: formatMoney(r.funded),
    amount: formatMoney(r.needs),
  });
  if (!r.gap_key) return room;
  return `${room} ${tr.t(r.gap_key, {
    paid_by: r.paid_by ?? "",
    later: r.later_pct,
    gap: formatMoney(r.unfunded),
  })}`;
}

/** When it starts, how sure the sizes are and where they come from, in the engine's sentences. */
export function whenText(
  tr: ReturnType<typeof useGame.getState>["tr"],
  impact: ImpactView,
): string[] {
  return [
    ...impact.when.map((w) => tr.event(w.key, w.args)),
    tr.t(`impact-sure-${impact.sureness}`),
    tr.event(impact.source.key, impact.source.args),
  ];
}

/** One claim on a bill (DEC-111 §4), in its maker's name: the figure said as the estimate's own line, its score once
 *  the law reaches the claim's horizon, and the maker's record. Every word is the engine's key. */
export function claimText(
  tr: ReturnType<typeof useGame.getState>["tr"],
  c: ClaimView,
): string {
  const said = tr.t(c.key, { who: tr.event(c.who.key, c.who.args), line: impactLine(tr, c.line) });
  return c.record_key ? `${said} ${tr.t(c.record_key)}` : said;
}

/** The claims heard on a bill, or nothing. */
export function ClaimLines({ claims }: { claims: ClaimView[] }) {
  const tr = useGame((s) => s.tr);
  if (claims.length === 0) return null;
  return (
    <div className="impact-claims" data-testid="impact-claims">
      <h5 className="sub small">{tr.t("impact-claims-heading")}</h5>
      <ul className="plain small">
        {claims.map((c, i) => (
          <li key={i} data-score={c.score ?? undefined}>
            {claimText(tr, c)}
          </li>
        ))}
      </ul>
    </div>
  );
}

/** What a bill does (DEC-111): the engine's estimate in its own sentences. What it does, what it costs, who gains and
 *  loses, when and how sure. The engine chooses the lines (`lead`) and the horizon; this only renders them. With a
 *  bill's id, "See it in full" opens its full sheet (every outcome at the three horizons, and where). */
/** The horizons the card's lead lines fall at, the card's own first. */
export function leadHorizons(lead: ImpactLine[], first: number): number[] {
  const out: number[] = [];
  for (const l of lead) if (!out.includes(l.horizon_months)) out.push(l.horizon_months);
  return out.sort((a, b) => (a === first ? -1 : b === first ? 1 : a - b));
}

export function ImpactLines({
  impact,
  bill,
}: {
  impact: ImpactView | null | undefined;
  bill?: number;
}) {
  const tr = useGame((s) => s.tr);
  const openSheet = useImpactSheet((s) => s.open);
  if (!impact) return null;
  const lead = impact.lines.filter((l) => l.lead);
  const c = impact.cost;
  const when = whenText(tr, impact);
  const room = roomText(tr, c);
  return (
    <section
      className="impact"
      data-testid="impact"
      aria-label={tr.t("impact-heading")}
    >
      <h4 className="sub">{tr.t("impact-heading")}</h4>
      {/* The card's horizon, and a later one where the engine leads there too (nothing shows yet at the first). */}
      {leadHorizons(lead, impact.horizon_months).map((months) => (
        <Fragment key={months}>
          <p className="small muted" data-testid={months === impact.horizon_months ? "impact-horizon" : "impact-horizon-later"}>
            {months === impact.horizon_months ? tr.t(impact.horizon_key) : tr.t(HORIZON_KEYS[months] ?? impact.horizon_key)}
            {months === impact.horizon_months && impact.in_time && <> · {tr.t("impact-in-time")}</>}
          </p>
          <ul className="plain" data-testid={months === impact.horizon_months ? "impact-lines" : "impact-lines-later"}>
            {lead
              .filter((l) => l.horizon_months === months)
              .map((l, i) => (
                <li key={i}>{impactLine(tr, l)}</li>
              ))}
          </ul>
        </Fragment>
      ))}
      <p className="small" data-testid="impact-cost">
        {costText(tr, c)}
      </p>
      {room && (
        // This year's budget against the bill (DEC-115): the engine's figures, formatted here.
        <p className="small" data-testid="impact-room">
          {room}
        </p>
      )}
      {impact.groups.length > 0 && (
        <p className="small" data-testid="impact-groups">
          {impact.groups.map((g) => tr.t(g.key)).join(" ")}
        </p>
      )}
      <p className="small muted" data-testid="impact-when">
        {when.join(" ")}
      </p>
      <ClaimLines claims={impact.claims} />
      {bill !== undefined && (
        <button
          type="button"
          className="btn btn-sm btn-ghost impact-open"
          onClick={(e) => openSheet(bill, e.currentTarget)}
          data-testid="impact-open"
        >
          {tr.t("ui-impact-open-sheet")}
        </button>
      )}
    </section>
  );
}

/**
 * A bill's own act (introduce, withdraw). Walking first (DEC-088, amended 2026-12-09): away from where it is done,
 * the default mode reads "Go to …" and walks there, as the other walk-first buttons do; in quick mode, or there
 * already, it reads its plain label and acts.
 */
function BillAct({ cmd, label, className, testid }: { cmd: CommandDto; label: string; className: string; testid: string }) {
  const tr = useGame((s) => s.tr);
  const busy = useGame((s) => s.busy);
  const perform = useGame((s) => s.perform);
  const visit = useGame((s) => s.visit);
  const quick = useGame((s) => s.quickMode);
  const pocket = useGame((s) => s.pocket);
  const office = useGame((s) => s.office);
  const there = goFirst(pocket, office, quick, cmd);
  if (there)
    return (
      <button
        type="button"
        className={className}
        disabled={busy}
        data-testid={`${testid}-go-to`}
        aria-label={tr.t("ui-walk-to-label", { place: placeName(tr, there), what: tr.t(`${label}-there`) })}
        onClick={() => void visit(there.location)}
      >
        <span aria-hidden="true">🚶 </span>
        {tr.t("ui-walk-to", { place: placeName(tr, there) })}
      </button>
    );
  return (
    <button type="button" className={className} disabled={busy} data-testid={testid} onClick={() => void perform(cmd)}>
      {tr.t(label)}
    </button>
  );
}

/** A ward's project rider, by the neighbourhoods it covers, not only "Ward 3" (playtest 2026-12-15). */
export function wardProject(tr: Translator, w: PlaceRef | undefined): string {
  if (!w) return tr.t("ui-earmark", { n: "?" });
  const hoods = w.within ?? [];
  return hoods.length > 0 ? tr.t("ui-earmark-in", { n: w.name, hoods: hoods.join(", ") }) : tr.t("ui-earmark", { n: w.name });
}

function clauseLabel(
  tr: ReturnType<typeof useGame.getState>["tr"],
  c: ClauseDto,
  town: TownView,
): string {
  switch (c.type) {
    case "earmark":
      return wardProject(tr, town.wards.find((w) => w.id === c.ward));
    case "sunset":
      return tr.t("ui-sunset", { years: c.years });
    case "pilot":
      return tr.t("ui-pilot", {
        place:
          town.neighborhoods.find((h) => h.id === c.neighborhood)?.name ?? "?",
      });
  }
}

export function BillCard({
  bill,
  template,
  town,
}: {
  bill: BillView;
  template: TemplateView | undefined;
  town: TownView;
}) {
  const tr = useGame((s) => s.tr);
  const busy = useGame((s) => s.busy);
  const perform = useGame((s) => s.perform);
  const [why, setWhy] = useState(false);
  const [editing, setEditing] = useState(false);
  const [params, setParams] = useState<ParamValue[]>(bill.params);
  const [clauses, setClauses] = useState<ClauseDto[]>(bill.clauses);
  const mine = bill.sponsor_is_player;
  const editable =
    mine && (bill.status === "draft" || (bill.status === "under_consideration" && !bill.awaiting_signature));
  const pending = bill.status === "under_consideration";

  const status =
    bill.status === "ended" && bill.end_reason
      ? tr.t(`end-${bill.end_reason}`)
      : statusText(tr, bill);
  const hasClause = (t: ClauseDto["type"]) => clauses.some((c) => c.type === t);
  // A bill drafted from a proposal (DEC-092): its name takes the proposal's arguments, and it is amended on the proposal's sheet.
  const fam = bill.family;
  const name = billName(tr, bill);
  const amendOnSheet = (e: { currentTarget: HTMLElement }) => {
    if (!fam) return;
    void useProposal
      .getState()
      .openProposal(
        {
          proposal: fam.proposal,
          family: bill.template,
          bill: bill.id,
          choices: fam.choices,
          params: bill.params,
        },
        { opener: e.currentTarget },
      );
  };

  return (
    <article className="bill" data-testid={`bill-${bill.id}`}>
      <div className="card-head">
        <h3 className="bill-title">
          {fam ? name.charAt(0).toUpperCase() + name.slice(1) : name}
        </h3>
        <span className={bill.status === "ended" ? "chip chip-muted" : "chip"}>
          {status}
        </span>
      </div>
      <p className="muted small">
        {tr.t("ui-est-cost", { amount: formatMoney(bill.est_annual_cost) })}
        {!mine && <> · {personName(tr, bill.sponsor_name)}</>}
      </p>
      {pending && bill.next_vote && bill.next_stage_key && (
        <p className="small">
          {tr.t("ui-next-vote", {
            stage: tr.t(bill.next_stage_key),
            date: formatDate(tr, bill.next_vote),
          })}
          <br />
          {/* Once it is voted through there is no count left to make: only who signs it. */}
          {!bill.awaiting_signature && (
            <strong>
              {bill.whip_exact
                ? tr.t("ui-whip", {
                    yes: formatExpected(bill.expected_yes),
                    seats: bill.seats,
                    needed: bill.needed,
                  })
                : tr.t("ui-whip-about", {
                    yes: bill.expected_yes,
                    seats: bill.seats,
                    needed: bill.needed,
                  })}
            </strong>
          )}
          {bill.signer && (
            <span data-testid="signer-lean">
              {bill.awaiting_signature ? "" : " · "}
              {signerText(tr, bill.signer)}
            </span>
          )}
          {bill.pass_pct !== undefined && (
            <>
              <br />
              <span className="small" data-testid="pass-chance">
                {tr.t(bill.whip_exact ? "ui-pass-chance" : "ui-pass-chance-about", { pct: bill.pass_pct })}
              </span>
            </>
          )}
        </p>
      )}
      {pending && <ForecastAbsent bill={bill} />}
      {bill.tabled_before_play && (
        <p className="small muted" data-testid="bill-before-play">
          {tr.t("ui-bill-before-play")}
        </p>
      )}
      {bill.replaces && (
        <p className="small" data-testid="bill-replaces">
          {tr.t("ui-bill-replaces")}
        </p>
      )}
      <ImpactLines impact={bill.impact} bill={bill.id} />
      {(bill.status === "enacted" || bill.status === "in_effect") && (
        <ul className="meters">
          <li>
            <span>
              {tr.t("ui-funded", { pct: Math.round(bill.funded_pct) })}
            </span>
            <span className="meter" aria-hidden="true">
              <span
                className="meter-fill"
                style={{ width: `${Math.min(100, bill.funded_pct)}%` }}
              />
            </span>
            <span className="num">{Math.round(bill.funded_pct)}%</span>
          </li>
          <li>
            <span>
              {tr.t("ui-progress", { pct: Math.round(bill.progress * 100) })}
            </span>
            <span className="meter" aria-hidden="true">
              <span
                className="meter-fill"
                style={{ width: `${Math.round(bill.progress * 100)}%` }}
              />
            </span>
            <span className="num">{Math.round(bill.progress * 100)}%</span>
          </li>
        </ul>
      )}
      {clauses.length > 0 && !editing && (
        <div className="tags">
          {clauses.map((c, i) => (
            <span key={i} className="chip chip-muted">
              {clauseLabel(tr, c, town)}
            </span>
          ))}
        </div>
      )}

      <div className="bill-actions">
        <button
          type="button"
          className="btn btn-sm btn-ghost"
          aria-expanded={why}
          onClick={() => setWhy(!why)}
        >
          {tr.t("ui-why")}
        </button>
        {/* How it came to pass, fail or lapse (the causal chain); "Why?" above is the bill's support and trade-offs. */}
        <WhyButton event={bill.outcome_event} label="ui-why-led" about={name} />
        {editable && fam && (
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={amendOnSheet}
            data-testid="bill-amend-proposal"
          >
            {tr.t("ui-amend-open")}
          </button>
        )}
        {editable && !fam && (
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            aria-expanded={editing}
            onClick={() => setEditing(!editing)}
          >
            {tr.t("ui-amend-open")}
          </button>
        )}
        {mine && bill.status === "draft" && (
          <BillAct
            cmd={{ type: "introduce_policy", policy: bill.id }}
            label="ui-introduce"
            className="btn btn-sm btn-primary"
            testid="bill-introduce"
          />
        )}
        {editable && (
          <BillAct
            cmd={{ type: "withdraw_policy", policy: bill.id }}
            label="ui-withdraw"
            className="btn btn-sm btn-ghost"
            testid="bill-withdraw"
          />
        )}
      </div>

      {editing && template && (
        <div className="bill-edit">
          <ParamSliders
            defs={template.params}
            values={params}
            onChange={setParams}
          />
          <h4 className="sub">{tr.t("ui-clauses")}</h4>
          <ul className="clause-list">
            {clauses.map((c, i) => (
              <li key={i}>
                {c.type === "earmark" ? (
                  <span className="clause-ward">
                    <select
                      className="input"
                      aria-label={tr.t("ui-add-earmark")}
                      value={c.ward}
                      onChange={(e) =>
                        setClauses(
                          clauses.map((x, j) =>
                            j === i
                              ? { type: "earmark", ward: Number(e.target.value) }
                              : x,
                          ),
                        )
                      }
                    >
                      {town.wards.map((w) => (
                        <option key={w.id} value={w.id}>
                          {wardProject(tr, w)}
                        </option>
                      ))}
                    </select>
                    {/* The ward's neighbourhoods in full: a phone's closed select cuts them off. */}
                    <span className="small muted" data-testid="earmark-hoods">
                      {wardProject(tr, town.wards.find((w) => w.id === c.ward))}
                    </span>
                  </span>
                ) : c.type === "pilot" ? (
                  <select
                    className="input"
                    aria-label={tr.t("ui-add-pilot")}
                    value={c.neighborhood}
                    onChange={(e) =>
                      setClauses(
                        clauses.map((x, j) =>
                          j === i
                            ? {
                                type: "pilot",
                                neighborhood: Number(e.target.value),
                              }
                            : x,
                        ),
                      )
                    }
                  >
                    {town.neighborhoods.map((h) => (
                      <option key={h.id} value={h.id}>
                        {h.name}
                      </option>
                    ))}
                  </select>
                ) : (
                  <select
                    className="input"
                    aria-label={tr.t("ui-add-sunset")}
                    value={c.years}
                    onChange={(e) =>
                      setClauses(
                        clauses.map((x, j) =>
                          j === i
                            ? { type: "sunset", years: Number(e.target.value) }
                            : x,
                        ),
                      )
                    }
                  >
                    {[2, 3, 4, 5, 8, 10].map((y) => (
                      <option key={y} value={y}>
                        {tr.t("ui-sunset", { years: y })}
                      </option>
                    ))}
                  </select>
                )}
                <button
                  type="button"
                  className="btn btn-sm btn-ghost"
                  onClick={() => setClauses(clauses.filter((_, j) => j !== i))}
                >
                  {tr.t("ui-remove")}
                </button>
              </li>
            ))}
          </ul>
          <div className="bill-actions">
            {town.wards.length > 0 && !hasClause("earmark") && (
              <button
                type="button"
                className="btn btn-sm btn-ghost"
                onClick={() =>
                  setClauses([
                    ...clauses,
                    { type: "earmark", ward: town.wards[0]?.id ?? 0 },
                  ])
                }
              >
                {tr.t("ui-add-earmark")}
              </button>
            )}
            {!hasClause("sunset") && (
              <button
                type="button"
                className="btn btn-sm btn-ghost"
                onClick={() =>
                  setClauses([...clauses, { type: "sunset", years: 4 }])
                }
              >
                {tr.t("ui-add-sunset")}
              </button>
            )}
            {town.neighborhoods.length > 0 && !hasClause("pilot") && (
              <button
                type="button"
                className="btn btn-sm btn-ghost"
                onClick={() =>
                  setClauses([
                    ...clauses,
                    {
                      type: "pilot",
                      neighborhood: town.neighborhoods[0]?.id ?? 0,
                    },
                  ])
                }
              >
                {tr.t("ui-add-pilot")}
              </button>
            )}
          </div>
          {pending && <p className="hint">{tr.t("ui-amend-cost")}</p>}
          <button
            type="button"
            className="btn btn-primary btn-block"
            disabled={busy}
            onClick={() => {
              void perform({
                type: "amend_policy",
                policy: bill.id,
                params,
                clauses,
              }).then(() => setEditing(false));
            }}
          >
            {tr.t("ui-amend")}
          </button>
        </div>
      )}

      {why && (
        <div className="why">
          <h4 className="sub">{tr.t("ui-support")}</h4>
          <SupportBars s={bill.support} />
          <TradeOffs effects={bill.side_effects} />
          {/* What the template's authors expect only where there is no estimate: the card reads from one (playtest
              2026-12-15: "Rents ease" under an estimate that says "Rents end higher"). */}
          {template && !bill.impact && template.secondary_keys.length > 0 && (
            <>
              <h4 className="sub">{tr.t("ui-secondary")}</h4>
              <ul className="plain">
                {template.secondary_keys.map((k) => (
                  <li key={k}>{tr.t(k)}</li>
                ))}
              </ul>
            </>
          )}
          {bill.ledger.length > 0 && (
            <>
              <h4 className="sub">{tr.t("ui-ledger")}</h4>
              <dl className="ledger">
                {bill.ledger.map((l) => (
                  <div key={l.key}>
                    <dt>{tr.t(`ledger-${l.key}`)}</dt>
                    <dd className="num">
                      {Math.abs(l.value) >= 100
                        ? formatMoney(l.value)
                        : l.value.toFixed(1)}
                    </dd>
                  </div>
                ))}
              </dl>
            </>
          )}
          {bill.votes.length > 0 && (
            <>
              <h4 className="sub">{tr.t("ui-votes")}</h4>
              <ul className="plain">
                {bill.votes.map((v, i) =>
                  v.unsigned ? (
                    // The player held the signing office and neither signed nor vetoed it (owner, 2026-12-16).
                    <li key={i} data-testid="vote-unsigned">
                      {formatDate(tr, v.date)}: {tr.t(v.passed ? "ui-vote-record-unsigned-law" : "ui-vote-record-unsigned-veto")}
                    </li>
                  ) : (
                    <li key={i}>
                      {formatDate(tr, v.date)}:{" "}
                      {tr.t("ui-vote-record", {
                        yes: v.yes,
                        no: v.no,
                        result: tr.t(
                          v.veto
                            ? "ui-vetoed"
                            : v.passed
                              ? "ui-passed"
                              : "ui-failed",
                        ),
                      })}
                      {v.absent && <span className="muted"> {tr.t("ui-vote-record-you-absent")}</span>}
                    </li>
                  ),
                )}
              </ul>
            </>
          )}
        </div>
      )}
    </article>
  );
}
