// A hotspot's sheet (DEC-088): what the recipe puts at the counter, the
// benches, a booth or the editor's desk, filtered by what the engine's place
// view offers now (./offers), through the forms and flows the place panel
// uses (DEC-079: the actions cost and route as anywhere else). The press,
// fundraising, the bribe and the leak are had with someone here (DEC-114,
// B5); an agenda hotspot also lists the place's visits, the decisions whose
// scene is here, an arc's scenes held here and today's events here. A talk hotspot (the steward's corner,
// the manager's desk) offers a word with whoever sits there, and the arcs' talk beats with them, through the
// store's `openTalk` as anywhere (the beat is a topic in the conversation). Services open the place panel,
// where their figures are. Nothing here decides an outcome.
import { useRef } from "react";
import type { CalendarEventView } from "../engine/protocol/CalendarEventView";
import type { NeedView } from "../engine/protocol/NeedView";
import type { PlacePanelView } from "../engine/protocol/PlacePanelView";
import type { HotspotDef } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { useGame } from "../state/gameStore";
import { VerbTalk } from "../components/talk/VerbTalk";
import { useScene } from "../components/exchange/sceneStore";
import { ChamberWhip } from "../components/Chamber";
import { Catalog, MyBills } from "../components/Desk";
import { DeskProposals } from "../components/proposal/ProposalList";
import { CaseworkHere } from "../components/asks/Asks";
import { DigHere } from "../components/notebook/Secrets";
import { Calendar } from "../components/CampaignCards";
import { ActionForm, type FormAction } from "../components/ActionForm";
import { capital } from "../components/DecisionSheet";
import { useSheetClose } from "../components/useSheetClose";
import { Verbs, WaitingHere } from "../screens/PlacePanel";
import { actionKey, placeName } from "../places/labels";
import { streetPeople } from "../components/talk/streetPeople";
import { FORM_ACTIONS, hotspotOffers, TALK_VERBS, TALKED, type HotspotContext, type TalkOffer } from "./offers";

export { hotspotOffers };

/** A verb's offer here, its late variant first (the envelope is late). */
const offerOf = (v: PlacePanelView, a: string) => v.actions.find((o) => o.action === a && o.late_night) ?? v.actions.find((o) => o.action === a);

/** Today's events held here (the calendar, DEC-114 §5): being here in their part is attending. */
function EventsHere({ events }: { events: readonly CalendarEventView[] }) {
  const tr = useGame((s) => s.tr);
  return (
    <section className="card" data-testid="hotspot-events">
      <h2>{tr.t("ui-interior-events")}</h2>
      <ul className="plain-list">
        {events.map((e) => {
          const state = e.attended ? tr.t("ui-cal-you-were-there") : e.expected ? tr.t("ui-cal-expected") : e.now ? tr.t("ui-cal-here-now") : null;
          return (
            <li key={e.id} data-testid={`hotspot-event-${e.id}`}>
              <strong>{capital(tr.event(e.name.key, e.name.args))}</strong>
              <span className="muted small">
                {" "}
                · {[e.part_key ? tr.t(e.part_key) : null, state].filter(Boolean).join(" · ")}
              </span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

/** An arc's scenes held here (the hall meeting at the lectern): opened as from Today, the scene's sheet says how to begin. */
function ScenesHere({ scenes, onOpen }: { scenes: readonly NeedView[]; onOpen: () => void }) {
  const tr = useGame((s) => s.tr);
  const busy = useGame((s) => s.busy);
  return (
    <section className="card" data-testid="hotspot-scenes">
      <h2>{tr.t("ui-waiting-here")}</h2>
      <ul className="plain-list">
        {scenes.map((n) => {
          if (n.target.type !== "scene") return null;
          const { arc, beat } = n.target;
          const title = capital(tr.event(n.title_key, n.args));
          return (
            <li key={`${arc}:${beat}`} className="hotspot-scene" data-testid={`hotspot-scene-${arc}`}>
              <strong>{title}</strong>
              <button
                type="button"
                className="btn btn-sm btn-primary"
                disabled={busy}
                aria-label={`${tr.t("ui-go")}: ${title}`}
                onClick={() => {
                  onOpen();
                  void useScene.getState().openScene(arc, beat);
                }}
              >
                {tr.t("ui-go")}
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

/**
 * A word with whoever sits at a talk hotspot (small notes 8): the arcs' talk beats with them first, each in its
 * own words ("Ask about short time"), then a plain word. Each opens the conversation with them, where the beat is
 * a topic; the conversation says what it costs.
 */
function TalkHere({ talk, view, onOpen }: { talk: TalkOffer; view: PlacePanelView; onOpen: () => void }) {
  const tr = useGame((s) => s.tr);
  const busy = useGame((s) => s.busy);
  const openTalk = useGame((s) => s.openTalk);
  const name = streetPeople(tr, view.people).find((e) => e.key === talk.key)?.name ?? "";
  const id = Number(talk.key.slice(1));
  const go = () => {
    onOpen();
    void openTalk(talk.key.startsWith("c") ? { type: "person", person: id } : { type: "ambient", slot: id });
  };
  return (
    <section className="card" data-testid="hotspot-talk" data-person={talk.key}>
      <h2>{name}</h2>
      {talk.beats.length > 0 && (
        <ul className="plain-list">
          {talk.beats.map((b) => {
            const title = capital(tr.event(b.label.key, b.label.args));
            return (
              <li key={`${b.arc}:${b.stage}.${b.beat}`} className="hotspot-scene" data-testid={`hotspot-talk-beat-${b.beat}`}>
                <strong>{title}</strong>
                <button type="button" className="btn btn-sm btn-primary" disabled={busy} aria-label={`${tr.t("ui-talk")}: ${title}`} onClick={go}>
                  {tr.t("ui-talk")}
                </button>
              </li>
            );
          })}
        </ul>
      )}
      <button type="button" className={talk.beats.length > 0 ? "btn" : "btn btn-primary"} disabled={busy} onClick={go} data-testid="hotspot-talk-open">
        {tr.t("ui-talk-to", { name })}
      </button>
    </section>
  );
}

export function HotspotSheet({ hotspot, view, onClose, ctx }: { hotspot: HotspotDef; view: PlacePanelView; onClose: () => void; ctx: HotspotContext }) {
  const tr = useGame((s) => s.tr);
  const campaign = useGame((s) => s.campaign);
  const openPanel = useGame((s) => s.openPanel);
  const ref = useRef<HTMLElement>(null);
  const [closing, requestClose, sheetRef] = useSheetClose(onClose, ref);
  const { actions, services, verbs, decisions, scenes, events, talk } = hotspotOffers(hotspot, view, ctx);
  const has = (a: string) => actions.includes(a);
  // The player's bills at the stages this hotspot handles.
  const statuses = [...new Set([...(has("introduce") || has("withdraw") || has("draft") ? ["draft"] : []), ...(has("amend") || has("withdraw") ? ["under_consideration"] : [])])];
  const whip = has("vote");
  const nothing = actions.length + services.length + verbs.length + decisions.length + scenes.length + events.length === 0 && talk === null;
  return (
    <>
      <div className={closing ? "sheet-scrim sheet-closing" : "sheet-scrim"} onClick={requestClose} aria-hidden="true" />
      <aside ref={sheetRef} className={closing ? "sheet place-panel sheet-closing" : "sheet place-panel"} aria-labelledby="hotspot-title" data-testid="interior-hotspot" data-hotspot={hotspot.id}>
        <div className="sheet-head">
          <div>
            <h2 id="hotspot-title">{tr.t(`interior-hotspot-${hotspot.id}`)}</h2>
            <p className="muted small">{placeName(tr, view.location)}</p>
          </div>
          <div className="sheet-tools">
            <button type="button" className="btn btn-ghost" onClick={requestClose} aria-label={tr.t("ui-close")}>
              ✕
            </button>
          </div>
        </div>
        <div className="sheet-body place-body">
          {nothing && <p className="muted">{tr.t("ui-interior-nothing")}</p>}
          {whip && <ChamberWhip />}
          {statuses.length > 0 && <MyBills statuses={statuses} testId="hotspot-bills" />}
          {has("draft") && <DeskProposals />}
          {has("draft") && <Catalog />}
          {has("file") && campaign && <Calendar c={campaign} />}
          {/* Decisions and an arc's scenes held here, and today's events here, come first: they are why the player came. */}
          {decisions.length > 0 && <WaitingHere v={{ decisions_here: decisions }} />}
          {scenes.length > 0 && <ScenesHere scenes={scenes} onOpen={onClose} />}
          {events.length > 0 && <EventsHere events={events} />}
          {talk && <TalkHere talk={talk} view={view} onOpen={onClose} />}
          {actions
            .filter((a) => TALK_VERBS.has(a) && !whip)
            .map((a) => (
              <section key={a} className="card" data-testid={`hotspot-action-${a}`}>
                <h2>{tr.t(actionKey(a))}</h2>
                <VerbTalk action={a} person={offerOf(view, a)?.with} to={view.location} here={view.here} topic={offerOf(view, a)?.topic ?? null} onOpen={onClose} />
              </section>
            ))}
          {actions
            .filter((a) => FORM_ACTIONS.has(a))
            .map((a) => (
              <section key={a} className="card" data-testid={`hotspot-action-${a}`}>
                <h2>{tr.t(actionKey(a))}</h2>
                <ActionForm action={a as FormAction} hood={a === "canvass" || a === "town_hall" || a === "speech" ? view.location.neighborhood : null} />
              </section>
            ))}
          {!whip && actions.some((a) => TALKED.has(a)) && (
            <p className="muted small" data-testid="hotspot-lobby-talk">
              {tr.t("ui-lobby-by-talking")}
            </p>
          )}
          {verbs.length > 0 && <Verbs v={{ verbs }} />}
          {services.map((s) => (
            <section key={s} className="card" data-testid={`hotspot-service-${s}`}>
              <h2>{tr.t(`service-${s}`)}</h2>
              <p className="muted small">{tr.t(s === "overheard" ? "ui-interior-listen-note" : "ui-interior-read-note")}</p>
              <button
                type="button"
                className="btn"
                onClick={() => {
                  onClose();
                  void openPanel(view.location.location);
                }}
              >
                {tr.t(s === "overheard" ? "ui-interior-listen" : "ui-interior-read")}
              </button>
            </section>
          ))}
          {has("casework") && <CaseworkHere />}
          {has("investigate") && <DigHere />}
        </div>
      </aside>
    </>
  );
}
