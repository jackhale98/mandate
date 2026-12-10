// What a hotspot offers now (DEC-088): the recipe says what is done at the
// counter, the desk or the lectern; the engine's place view says what the
// place offers now, and the hotspot shows the overlap. A hotspot's `verbs`
// (round 10: the tour on the shop floor, the gate at the gate) are the view's
// visit verbs it names, by id or, for an arc's visit beat, by its button key
// (`name_key`). An `agenda` hotspot
// (the editor's desk, the meeting room's lectern) also carries what else the
// view says is done at this place: its visit verbs no hotspot of the room
// names (an arc's visit beats among them), the decisions whose scene is here, an arc's scenes held here
// (the pocket's needs, by the place the engine gives them) and the calendar's
// events held here today (the pocket's fortnight). A `talk` hotspot (the
// steward's corner, the manager's desk; small notes 8) offers a word with
// whoever the room seated on its spot, and the arcs' talk beats the view says
// that person has here (`talks_here`). Pure: no store, no DOM. Nothing
// here decides an outcome; it only filters what the engine sent.
import type { CalendarEventView } from "../engine/protocol/CalendarEventView";
import type { DecisionView } from "../engine/protocol/DecisionView";
import type { NeedView } from "../engine/protocol/NeedView";
import type { PlacePanelView } from "../engine/protocol/PlacePanelView";
import type { TalkHereView } from "../engine/protocol/TalkHereView";
import type { VerbOfferView } from "../engine/protocol/VerbOfferView";
import type { HotspotDef } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { sameLocation } from "../state/routing";

/** The agenda verbs had in conversation (DEC-114, B5): a hotspot names whom with (`OfferView.with`). */
export const TALK_VERBS: ReadonlySet<string> = new Set(["press", "fundraise", "take_bribe", "leak_file"]);
/** Actions with a form of their own (the place panel's `ActionForm`). */
export const FORM_ACTIONS: ReadonlySet<string> = new Set(["canvass", "town_hall", "speech", "rest", "advertise", "dip_funds"]);
/** Lobbying is a conversation (M6 note 29): a hotspot says so. */
export const TALKED: ReadonlySet<string> = new Set(["lobby", "trade_favor"]);

export interface HotspotContext {
  /** Advertising is only offered in a campaign (as in the place panel). */
  inCampaign: boolean;
  /** The pocket's fortnight: the events held where the player is today. */
  events?: readonly CalendarEventView[];
  /** The pocket's needs: an arc's scenes are had at their place's agenda hotspot (the hall meeting at the lectern). */
  needs?: readonly NeedView[];
  /** The verbs the room's hotspots name (`placedVerbs`): the agenda lists the view's others. */
  placed?: readonly string[];
  /** Who the room seated where: spot id → the person's key (`c<id>`, `a<slot>`; ./cast). A `talk` hotspot offers a word with them. */
  seated?: Readonly<Record<string, string>>;
}

/** A word at a `talk` hotspot: with whoever sits on its spot, and the arcs' talk beats with them here. */
export interface TalkOffer {
  /** The person's key (`c<id>` for someone stored, `a<slot>` for a passer-by). */
  key: string;
  beats: TalkHereView[];
}

/** The verbs a room's hotspots name (ids and arc beats' button keys). */
export const placedVerbs = (hotspots: readonly Pick<HotspotDef, "verbs">[]): string[] => [...new Set(hotspots.flatMap((h) => h.verbs ?? []))];

/** Whether a hotspot's list of verbs names a view's verb (by id, or an arc beat by its button key). */
const names = (keys: readonly string[], o: VerbOfferView) => keys.includes(o.verb) || keys.includes(o.name_key);

export interface HotspotOffers {
  actions: string[];
  services: string[];
  /** The verbs the hotspot names; at an agenda hotspot also the place's others. */
  verbs: VerbOfferView[];
  decisions: DecisionView[];
  /** An arc's scenes held here (`NeedTargetDto` scene with this place). */
  scenes: NeedView[];
  events: CalendarEventView[];
  /** A `talk` hotspot's word with whoever sits on its spot (null: nobody there). */
  talk: TalkOffer | null;
}

/** Whom a `talk` hotspot is had with now: the person seated on its spot, with their talk beats here. */
function talkOffer(h: HotspotDef, v: Pick<PlacePanelView, "talks_here">, ctx: HotspotContext): TalkOffer | null {
  if (!h.talk) return null;
  const key = ctx.seated?.[h.talk];
  if (!key) return null;
  const id = key.startsWith("c") ? Number(key.slice(1)) : null;
  return { key, beats: id === null ? [] : (v.talks_here ?? []).filter((b) => b.person === id) };
}

/** What a hotspot offers now: its actions the place view lists (late ones only as late-night offers), its services, and the place's agenda where it is had. */
export function hotspotOffers(h: HotspotDef, v: Pick<PlacePanelView, "actions" | "services" | "verbs" | "decisions_here" | "location" | "talks_here">, ctx: HotspotContext = { inCampaign: true }): HotspotOffers {
  const agenda = h.agenda === true;
  return {
    actions: (h.actions ?? []).filter((a) => (a !== "advertise" || ctx.inCampaign) && v.actions.some((o) => o.action === a && (!h.late || o.late_night))),
    services: (h.services ?? []).filter((s) => v.services.includes(s)),
    verbs: (v.verbs ?? []).filter((o) => names(h.verbs ?? [], o) || (agenda && !names(ctx.placed ?? [], o))),
    decisions: agenda ? [...(v.decisions_here ?? [])] : [],
    scenes: agenda ? (ctx.needs ?? []).filter((n) => n.target.type === "scene" && n.target.place !== null && sameLocation(n.target.place, v.location.location)) : [],
    events: agenda ? (ctx.events ?? []).filter((e) => e.today && sameLocation(e.place.location, v.location.location)) : [],
    talk: talkOffer(h, v, ctx),
  };
}

/** Whether a hotspot has anything to show now (one with nothing is not offered). */
export const offersSomething = (o: HotspotOffers) => o.actions.length + o.services.length + o.verbs.length + o.decisions.length + o.scenes.length + o.events.length > 0 || o.talk !== null;
