// How places are named and pictured (presentation only; the engine's place
// registry says what each kind offers). Emoji are decorative: every place is
// also named in text (DEC-051).
import type { LocationView } from "../engine/protocol/LocationView";
import type { TownPlacesView } from "../engine/protocol/TownPlacesView";
import type { Translator } from "../i18n/fluent";

const ICONS: Record<string, string> = {
  home: "🏠",
  streets: "🚶",
  council_chamber: "🏛️",
  town_hall: "🏢",
  diner: "☕",
  market: "🧺",
  school: "🏫",
  clinic: "🏥",
  community_centre: "🏘️",
  park: "🌳",
  news_office: "📰",
  party_office: "🎗️",
  union_hall: "✊",
  business_association: "💼",
  factory: "🏭",
  port: "⚓",
  farm: "🌾",
  mine: "⛏️",
  quarry: "🪨",
  oil_field: "🛢️",
  mill: "🪵",
  hotel: "🏨",
  university: "🎓",
  tech_campus: "💻",
  regional_assembly: "🏛️",
  parliament: "🏛️",
  executive_residence: "🏰",
  // Hidden places, once found (G2).
  back_room: "🚪",
  works_yard: "🧱",
  allotments: "🥕",
  lookout: "🔭",
};

export function placeIcon(kind: string): string {
  return ICONS[kind] ?? "📍";
}

/** A neighbourhood's name as shown: its own, or the engine's key for it (the centre, which has its town's name: "Larkowick town centre"). */
export function hoodLabel(tr: Translator, name: string, key?: string | null, args?: Record<string, string> | null): string {
  return key ? tr.t(key, args ?? {}) : name;
}

/** A location's display name: its proper name, else its own name as the engine keys it (a plant: "Kesbridge smelter"), else its kind (streets name their neighbourhood). */
export function placeName(tr: Translator, l: Pick<LocationView, "kind_key" | "name" | "name_key" | "name_args" | "neighborhood_name" | "neighborhood_key" | "neighborhood_args">): string {
  if (l.kind_key === "streets") return tr.t("ui-streets-of", { hood: hoodLabel(tr, l.neighborhood_name, l.neighborhood_key, l.neighborhood_args) });
  if (l.name) return l.name;
  if (l.name_key) return tr.event(l.name_key, l.name_args ?? {});
  return tr.t(`place-${l.kind_key}`);
}

/** A building's sign in the street: its place named as the town's list names it (a plant by its own name), else by its building. */
export function signName(tr: Translator, town: TownPlacesView, b: { place: number | null; name: string; kind: string }): string {
  for (const h of town.neighborhoods)
    for (const s of h.spots) {
      const l = s.location.location;
      if (l.type === "place" && l.place === b.place) return placeName(tr, s.location);
    }
  return b.name || tr.t(`place-${b.kind}`);
}

/** Fluent key of an action's display name. */
export function actionKey(action: string, late = false): string {
  return late ? `action-${action.replace(/_/g, "-")}-late` : `action-${action.replace(/_/g, "-")}`;
}
