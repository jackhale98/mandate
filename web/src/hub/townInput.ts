// What the town layout needs from the game: the data the engine already
// exposes for a town, nothing more (DEC-079: places come from the simulation;
// DEC-009: walking is UI state). Adapters read the existing protocol views;
// the protocol and the engine are unchanged.
import type { HiddenLotView } from "../engine/protocol/HiddenLotView";
import type { LocationDto } from "../engine/protocol/LocationDto";
import type { MunicipalityView } from "../engine/protocol/MunicipalityView";
import type { TownPlacesView } from "../engine/protocol/TownPlacesView";

/** Neighbourhood kinds the engine generates (`hood-<kind>` in Fluent). Unknown kinds lay out like `inner`. */
export type HoodKind = "core" | "inner" | "waterfront" | "industrial" | "suburb" | "rural";
export const HOOD_KINDS: readonly HoodKind[] = ["core", "inner", "waterfront", "industrial", "suburb", "rural"];

export interface TownHood {
  id: number;
  name: string;
  /** A `HoodKind`, as the engine sends it. */
  kind: string;
}

export interface TownPlace {
  id: number;
  /** Place-registry key (`content/base/places.jsonc`), e.g. `town_hall`. */
  kind: string;
  /** A generated proper name, or empty. */
  name: string;
  /** The neighbourhood id it stands in. */
  neighborhood: number;
}

export type TownLocation = LocationDto;

/** A hidden place (G2): planned with the others (finding it moves nothing), drawn as an ordinary building. */
export interface HiddenLot {
  place: number;
  /** The ordinary building kind it stands in (`shop`, `warehouse`, `shed`, `terrace`). */
  looksLike: string;
  /** Found: listed and named like any place, its sign up, and still drawn as the building it stands in. */
  found?: boolean;
}

export interface TownInput {
  municipality: string;
  neighborhoods: TownHood[];
  /** Every place the plan stands, by id: the listed ones and the hidden ones not found yet. */
  places: TownPlace[];
  /** The hidden places (among `places`): the dress draws one not found yet plain, unnamed and shut, and one found as itself in the same walls. */
  hidden?: HiddenLot[];
  /** The player's home neighbourhood (their house stands there), if any. */
  home: number | null;
  /** Where the player is now. */
  location: TownLocation;
}

/** The hidden lots a view sends (G2), as plan places (unnamed) and dress lots. */
export function hiddenOf(lots: readonly HiddenLotView[] | undefined): { places: TownPlace[]; hidden: HiddenLot[] } {
  return {
    places: (lots ?? []).map((l) => ({ id: l.place, kind: l.kind_key, name: "", neighborhood: l.neighborhood })),
    hidden: (lots ?? []).map((l) => ({ place: l.place, looksLike: l.looks_like })),
  };
}

/** The hidden places found (G2), as dress lots: listed already, drawn in the building they stand in. */
export function foundOf(lots: readonly HiddenLotView[] | undefined): HiddenLot[] {
  return (lots ?? []).map((l) => ({ place: l.place, looksLike: l.looks_like, found: true }));
}

/** The player's town, from the `town` query (`TownPlacesView`). */
export function townInputFromView(view: TownPlacesView): TownInput {
  const places: TownPlace[] = [];
  for (const h of view.neighborhoods) {
    for (const s of h.spots) {
      const l = s.location.location;
      if (l.type !== "place") continue;
      places.push({ id: l.place, kind: s.location.kind_key, name: s.location.name, neighborhood: h.id });
    }
  }
  const lots = hiddenOf(view.hidden);
  return {
    municipality: view.municipality,
    neighborhoods: view.neighborhoods.map((h) => ({ id: h.id, name: h.name, kind: h.kind })),
    // By id, as the plan reads them: the same list before and after a hidden place is found.
    places: [...places, ...lots.places].sort((a, b) => a.id - b.id),
    hidden: [...lots.hidden, ...foundOf(view.found)],
    home: view.home_neighborhood,
    location: view.location,
  };
}

/** Any town on the map, from the `municipality` query (a visit: no home; the player starts on the central streets). */
export function townInputFromMunicipality(view: MunicipalityView): TownInput {
  const centre = view.neighborhoods.find((h) => h.kind === "core") ?? view.neighborhoods[0];
  return {
    municipality: view.name,
    neighborhoods: view.neighborhoods.map((h) => ({ id: h.id, name: h.name, kind: h.kind })),
    places: [...view.places.map((p) => ({ id: p.id, kind: p.kind, name: p.name, neighborhood: p.neighborhood })), ...hiddenOf(view.hidden).places].sort((a, b) => a.id - b.id),
    hidden: [...hiddenOf(view.hidden).hidden, ...foundOf(view.found)],
    home: null,
    location: centre ? { type: "street", neighborhood: centre.id } : { type: "home" },
  };
}
