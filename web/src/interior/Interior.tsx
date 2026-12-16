// Inside a place (DEC-088): the room the player walked into from the street,
// over the street, single screen. The room is the recipe composed from a
// keyed seed (presentation, DEC-085); who is in it and what it offers come
// from the engine's place view (DEC-079): people go on the recipe's spots by
// how the view says they are here (./cast), hotspots show only what the view
// offers now (late ones late at night), and both run through the existing
// flows: talking through the store's `openTalk`, actions through the place
// panel's forms (./HotspotSheet). A short fade in and out (none with reduced
// motion). The dialogue mode attaches through ./stage.
import { useEffect, useMemo, useRef, useState } from "react";
import type { HotspotDef } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import type { ArtPack } from "../../../tools/pixelkit/art/mandate/pack";
import { artPack } from "../hub/townWorkerClient";
import { LIGHT_EASE_MS, PASSAGE_EASE_MS, shownMinutes } from "../hub/turnClock";
import { useGame } from "../state/gameStore";
import { useSheetsCover } from "../components/sheetCover";
import { streetPeople } from "../components/talk/streetPeople";
import { placeName } from "../places/labels";
import { castRoom, rankCast, type CastPerson } from "./cast";
import { isSeatHotspot, playerSeat, retargetHotspots } from "./seat";
import { HotspotSheet } from "./HotspotSheet";
import { hotspotOffers, offersSomething, placedVerbs, type HotspotContext } from "./offers";
import { InteriorView, type Near, type RoomPerson } from "./interiorView";
import { recipeFromView } from "./recipes";
import { roomFor } from "./roomCache";
import { setTalkStage, useTalkStage, type TalkStage } from "../components/talk/stage";
import { keepLook, lookVariant } from "../components/portrait/look";
import "./interior.css";
import { useProposal } from "../components/proposal/proposalStore";
import { powerProfile, reducedMotion, useSettings } from "../state/settings";

/** What tests see (`window.__interior`). */
interface InteriorProbe {
  view: InteriorView;
  place: number;
  recipe: string;
  people: RoomPerson[];
  hotspots: string[];
  /** The player's own desk, where the room has one. */
  seat: { x: number; y: number } | null;
}
declare global {
  interface Window {
    __interior?: InteriorProbe | null;
  }
}

/** The fade in and out, ms (matches interior.css). */
export const FADE_MS = 220;
/** After this, the staff thins to one of each (the evening). */
const EVENING = 19 * 60;

function hash(s: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h;
}

export function Interior() {
  const tr = useGame((s) => s.tr);
  const inside = useGame((s) => s.interior);
  const v = useGame((s) => s.interiorPlace);
  const pocket = useGame((s) => s.pocket);
  const passage = useGame((s) => s.passage?.phase ?? null);
  const busy = useGame((s) => s.busy);
  const openTalk = useGame((s) => s.openTalk);
  const leaveInterior = useGame((s) => s.leaveInterior);
  const openPanel = useGame((s) => s.openPanel);
  const inCampaign = useGame((s) => s.campaign?.in_campaign ?? false);
  const fortnight = useGame((s) => s.pocket?.fortnight);
  const needs = useGame((s) => s.pocket?.needs_you);
  const modal = useGame((s) => s.townMapOpen || s.electionNight);
  const sheets = useGame((s) => [s.pocketOpen && "pocket", s.openPlace !== null && "place", s.character !== null && "character", s.decision !== null && "decision", s.story !== null && "story", s.talk !== null && "talk"].filter(Boolean).join(" "));
  const stageRef = useRef<HTMLDivElement>(null);
  const viewRef = useRef<InteriorView | null>(null);
  const [pack, setPack] = useState<ArtPack | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [hot, setHot] = useState<HotspotDef | null>(null);
  const proposalOpen = useProposal((s) => s.open !== null);
  const [leaving, setLeaving] = useState(false);
  const [near, setNear] = useState<string | null>(null);
  const [ready, setReady] = useState(false);
  const minutes = shownMinutes(pocket, passage) ?? 12 * 60;
  const easeMs = passage ? PASSAGE_EASE_MS : LIGHT_EASE_MS;
  const late = (pocket?.slots_left ?? 1) <= 0;
  const recipe = recipeFromView(v?.interior);
  const placeLabel = v ? placeName(tr, v.location) : "";

  useEffect(() => {
    let live = true;
    artPack()
      .then((p) => live && setPack(p))
      .catch((e: unknown) => live && setFailed(e instanceof Error ? e.message : String(e)));
    return () => {
      live = false;
    };
  }, []);

  // The room: composed once per place, recipe version and seed (the view is fetched again after every command).
  const recipeKey = recipe ? `${recipe.id}@${recipe.version}` : "";
  const room = useMemo(
    () => (pack && recipe && inside ? roomFor(pack, recipe, inside.place, inside.townSeed) : null),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [pack, recipeKey, inside?.place, inside?.townSeed],
  );

  // The people present on their spots (the engine says who; this says where).
  const people = useMemo((): RoomPerson[] => {
    if (!room || !recipe || !v) return [];
    const entries = streetPeople(tr, v.people);
    const byKey = new Map(entries.map((e) => [e.key, e]));
    const cast: CastPerson[] = [];
    v.people.forEach((p, i) => {
      const key = p.id !== null ? `c${p.id}` : p.ambient_slot !== null ? `a${p.ambient_slot}` : null;
      if (key && byKey.has(key)) cast.push({ key, hereAs: v.here_as[i] ?? "visitor" });
    });
    // Whoever has an arc's word with the player here first (the steward's corner is theirs), then the "!" (./cast).
    const talks = new Set((v.talks_here ?? []).map((b) => `c${b.person}`));
    const news = new Set(entries.filter((e) => e.marker === "news").map((e) => e.key));
    return castRoom(room, recipe, rankCast(cast, talks, news), { fullStaff: minutes < EVENING }).map((pl) => {
      const e = byKey.get(pl.key);
      return { ...pl, label: e?.label ?? null, ...(e ? { marker: e.marker, tagLabel: e.tagLabel } : {}), variant: e ? lookVariant(e.key) : 100 + (hash(`${room.seed}:${pl.key}`) % 997) };
    });
  }, [room, recipe, v, tr, minutes]);

  // The hotspots offered now: the engine's view filters the recipe's (late ones only late at night); an agenda
  // hotspot also carries the place's visits no other hotspot names, scenes and today's events here, and a talk
  // hotspot a word with whoever sits on its spot (./offers).
  const seated = useMemo(() => Object.fromEntries(people.filter((p) => !p.extra && p.spot !== null).map((p) => [p.spot as string, p.key])), [people]);
  const ctx = useMemo((): HotspotContext => ({ inCampaign, events: fortnight ?? [], needs: needs ?? [], placed: room ? placedVerbs(room.hotspots) : [], seated }), [inCampaign, fortnight, needs, room, seated]);
  const hotspots = useMemo(() => (room && v ? retargetHotspots(room, room.hotspots).filter((h) => (!h.late || late) && offersSomething(hotspotOffers(h, v, ctx))) : []), [room, v, late, ctx]);

  // The player's own desk (the chamber): the one nearest the door along a clear aisle.
  const seat = useMemo(() => (room ? (playerSeat(room)?.seat ?? null) : null), [room]);
  const voteSpot = room && v ? hotspots.find((h) => isSeatHotspot(room, h) && hotspotOffers(h, v, ctx).actions.includes("vote")) : undefined;

  // The latest values the view's callbacks read (it is made once per room).
  const latest = useRef({ busy, hotspots, people, sheets: "", seat });
  const leave = () => {
    if (reducedMotion()) leaveInterior();
    else setLeaving(true);
  };
  const leaveRef = useRef(leave);
  useEffect(() => {
    latest.current = { busy, hotspots, people, seat, sheets: [sheets, hot ? "hotspot" : ""].filter(Boolean).join(" ") };
    leaveRef.current = leave;
  });

  // The room's view: made once per room.
  useEffect(() => {
    const stage = stageRef.current;
    if (!stage || !room || !pack || !inside) return;
    const hint = (n: NonNullable<Near>): string | null => {
      if (n.kind === "person") return tr.t("ui-interior-hint-person", { name: latest.current.people.find((p) => p.key === n.key)?.label ?? "" });
      if (n.kind === "hotspot") return tr.t("ui-interior-hint-hotspot", { what: tr.t(`interior-hotspot-${n.id}`) });
      return tr.t("ui-interior-hint-door");
    };
    const view = new InteriorView(stage, {
      room,
      pack,
      minutes,
      reducedMotion: reducedMotion(),
      // The battery saver (Settings): fewer frames while someone walks.
      maxFps: powerProfile().maxFps,
      label: tr.t("ui-interior-label", { place: placeLabel }),
      hotspots: latest.current.hotspots,
      hotspotLabel: (h) => tr.t(`interior-hotspot-${h.id}`),
      seat: latest.current.seat,
      doorLabel: tr.t("ui-interior-door"),
      onTalk: (key) => {
        if (latest.current.busy) return;
        const id = Number(key.slice(1));
        void openTalk(key.startsWith("c") ? { type: "person", person: id } : { type: "ambient", slot: id });
      },
      onHotspot: (h) => setHot(h),
      // Escape or the door while a sheet is open (a conversation, a hotspot) is the sheet's, not the room's.
      onLeave: () => {
        if (!latest.current.sheets) leaveRef.current();
      },
      onNear: (n) => {
        if (!n) setNear(null);
        else if (n.kind === "person") setNear(tr.t("ui-interior-near-person", { name: latest.current.people.find((p) => p.key === n.key)?.label ?? "" }));
        else if (n.kind === "hotspot") setNear(tr.t("ui-interior-near-hotspot", { what: tr.t(`interior-hotspot-${n.id}`) }));
        else setNear(tr.t("ui-interior-near-door"));
      },
      hint,
    });
    viewRef.current = view;
    view.setPeople(latest.current.people);
    view.focus();
    setReady(true);
    return () => {
      view.destroy();
      viewRef.current = null;
      window.__interior = null;
      setReady(false);
    };
    // The view is made once per room; it reads the rest through `latest`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [room, pack]);

  useEffect(() => {
    // The view was made with the people present (they are simply there); later changes walk in and out.
    viewRef.current?.setPeople(people, true);
    for (const p of people) if (!p.extra) keepLook(p.key, p.variant);
  }, [people, ready]);
  useEffect(() => {
    viewRef.current?.setHotspots(hotspots);
  }, [hotspots, ready]);
  useEffect(() => {
    viewRef.current?.setMinutes(minutes, reducedMotion() ? 0 : easeMs);
  }, [minutes, easeMs, ready]);
  // Settings changed with the room open: the battery saver and the motion setting apply from now.
  const saver = useSettings((s) => s.batterySaver);
  const motion = useSettings((s) => s.motion);
  useEffect(() => {
    viewRef.current?.setMaxFps(powerProfile(saver).maxFps);
  }, [saver, ready]);
  useEffect(() => {
    viewRef.current?.setReducedMotion(reducedMotion());
  }, [motion, ready]);
  // Nothing animates where nobody sees it (a conversation over a portrait covers the room too; framed in
  // the room, it shows the speakers instead).
  const sheetCovers = useSheetsCover(stageRef, [sheets, hot ? "hotspot" : ""].filter(Boolean).join(" "));
  const portrait = useTalkStage((s) => s.mode === "portrait");
  const settingsOpen = useSettings((s) => s.open);
  const covered = modal || sheetCovers || hot !== null || portrait || settingsOpen;
  const coveredNow = useRef(covered);
  useEffect(() => {
    coveredNow.current = covered;
    if (viewRef.current) viewRef.current.paused = covered;
  }, [covered, ready]);

  // Dialogue mode (DEC-093): inside, the room is the talk stage (as the street is outside): a conversation with
  // someone beside the player is framed here, both facing each other above the dialogue box, with the speech
  // bubbles on them (../components/talk/TalkSheet dims the rest). The street's stage comes back on the way out.
  useEffect(() => {
    const v = viewRef.current;
    const el = stageRef.current;
    if (!ready || !v || !el) return;
    const inset = (boxTop: number) => Math.max(0, el.getBoundingClientRect().bottom - boxTop);
    const before = useTalkStage.getState().stage;
    const stage: TalkStage = {
      canFrame: (key) => !coveredNow.current && v.canTalk(key),
      begin: (key, boxTop) => void v.beginTalk(key, inset(boxTop)),
      cover: (boxTop) => v.setTalkInset(inset(boxTop)),
      speaking: (who) => v.setSpeaking(who),
      end: () => v.endTalk(),
      anchors: () => {
        const a = v.talkAnchors();
        if (!a) return null;
        const r = el.getBoundingClientRect();
        return {
          player: { x: r.left + a.player.x, y: r.top + a.player.y },
          person: { x: r.left + a.person.x, y: r.top + a.person.y },
          scale: a.tile,
          bounds: { left: r.left, top: r.top, right: r.right, bottom: r.bottom },
        };
      },
      onFrame: (fn) => v.addFrameListener(fn),
      lookOf: (key) => (v.shows(key) ? lookVariant(key) : null),
      focus: () => v.focus(),
    };
    setTalkStage(stage);
    return () => {
      v.endTalk();
      if (useTalkStage.getState().stage === stage) setTalkStage(before);
    };
  }, [ready]);

  useEffect(() => {
    const view = viewRef.current;
    if (!view || !inside) return;
    window.__interior = { view, place: inside.place, recipe: inside.recipe, people, hotspots: hotspots.map((h) => h.id), seat: seat ? { x: seat.x, y: seat.y } : null };
  }, [people, hotspots, inside, ready, seat]);

  // A recipe the bundle lacks (or a failed pack): back to the street; the panel is the way in.
  useEffect(() => {
    if (inside && v && !recipe) leaveInterior();
  }, [inside, v, recipe, leaveInterior]);

  if (!inside) return null;
  return (
    <div className={`interior${leaving ? " interior-leaving" : ""}${reducedMotion() ? " interior-quick" : ""}`} data-testid="interior" data-place={inside.place} data-recipe={inside.recipe} data-ready={ready ? "1" : "0"}>
      <div ref={stageRef} className="interior-stage" />
      {failed && <p className="muted small interior-failed">{failed}</p>}
      <div className="interior-bar">
        {seat && (
          <button type="button" className="btn btn-sm interior-seat" onClick={() => viewRef.current?.walkToSeat()} disabled={!ready || busy} data-testid="interior-seat">
            {tr.t("ui-interior-seat")}
          </button>
        )}
        {voteSpot && (
          <button type="button" className="btn btn-sm btn-primary interior-vote" onClick={() => viewRef.current?.walkToHotspot(voteSpot.id)} disabled={!ready || busy} data-testid="interior-vote">
            {tr.t("ui-interior-vote")}
          </button>
        )}
        {/* Everything here as a list (DEC-051): the place's panel, over the room. */}
        <button type="button" className="btn btn-sm interior-list" onClick={() => inside && void openPanel(inside.location)} disabled={busy} data-testid="interior-list">
          {tr.t("ui-interior-list")}
        </button>
        <button type="button" className="btn btn-sm interior-leave" onClick={() => leave()} data-testid="interior-leave">
          {tr.t("ui-interior-leave")}
        </button>
      </div>
      <span className="visually-hidden" aria-live="polite" data-testid="interior-announce">
        {near ?? tr.t("ui-interior-entered", { place: placeLabel })}
      </span>
      <div
        className="interior-veil"
        aria-hidden="true"
        onAnimationEnd={() => {
          if (leaving) leaveInterior();
        }}
      />
      {/* A proposal's sheet takes the window's place on a phone, not a layer over it (playtest 2026-12-15); the window
          is back when it closes. */}
      {hot && v && (
        <div className="under-sheet" data-under={proposalOpen ? "true" : undefined}>
          <HotspotSheet
            hotspot={hot}
            view={v}
            ctx={ctx}
            onClose={() => {
              setHot(null);
              viewRef.current?.focus();
            }}
          />
        </div>
      )}
    </div>
  );
}
