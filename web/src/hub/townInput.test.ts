import type { TownPlacesView } from "../engine/protocol/TownPlacesView";
import { checkTownV2 } from "./layoutV2/check";
import { geoFromInput, layoutTownV2 } from "./layoutV2";
import { townInputFromMunicipality, townInputFromView } from "./townInput";
import { buildingOfPlace, townSeed } from "./townLayout";

describe("adapters from the protocol views", () => {
  it("reads the player's town from TownPlacesView, and the layout puts the player where the engine says", () => {
    const loc = (location: TownPlacesView["location"], kind_key: string, name: string, hood: number) => ({
      location: { location, kind_key, name, neighborhood: hood, neighborhood_name: "" },
      actions: [],
      late_night: [],
      services: [],
      verbs: [],
      here: false,
    });
    const view: TownPlacesView = {
      municipality: "Ashford",
      location: { type: "place", place: 7 },
      home_neighborhood: 2,
      character: null,
      neighborhoods: [
        { id: 1, name: "Centre", kind: "core", is_home: false, in_ward: false, ward_number: 1, top_concern_key: null, concern_knowledge: { level: "unknown", as_of: null, stale: false, lead: null }, spots: [loc({ type: "street", neighborhood: 1 }, "streets", "", 1), loc({ type: "place", place: 7 }, "town_hall", "", 1)] },
        { id: 2, name: "Leafy", kind: "suburb", is_home: true, in_ward: true, ward_number: 1, top_concern_key: null, concern_knowledge: { level: "unknown", as_of: null, stale: false, lead: null }, spots: [loc({ type: "home" }, "home", "", 2), loc({ type: "place", place: 9 }, "diner", "Vera's", 2)] },
      ],
      hidden: [],
      found: [],
    };
    const input = townInputFromView(view);
    expect(input).toEqual({
      municipality: "Ashford",
      neighborhoods: [
        { id: 1, name: "Centre", kind: "core" },
        { id: 2, name: "Leafy", kind: "suburb" },
      ],
      places: [
        { id: 7, kind: "town_hall", name: "", neighborhood: 1 },
        { id: 9, kind: "diner", name: "Vera's", neighborhood: 2 },
      ],
      hidden: [],
      home: 2,
      location: { type: "place", place: 7 },
    });
    const { plan, map } = layoutTownV2(input, geoFromInput(input), townSeed("1", input.municipality), { home: input.home, location: input.location });
    expect(checkTownV2(map, plan, input)).toEqual([]);
    expect(map.start).toBe(buildingOfPlace(map, 7)?.front);
  });

  it("reads any town from MunicipalityView (a visit: no home, start on the central streets)", () => {
    const input = townInputFromMunicipality({
      id: 3,
      name: "Belstead",
      neighborhoods: [
        { id: 4, name: "Docks", kind: "waterfront", population: 1 },
        { id: 5, name: "Middle", kind: "core", population: 1 },
      ],
      places: [{ id: 8, kind: "port", name: "", neighborhood: 4 }],
    } as never);
    expect(input.home).toBeNull();
    expect(input.location).toEqual({ type: "street", neighborhood: 5 });
    const { plan, map } = layoutTownV2(input, geoFromInput(input), 2, { home: null, location: input.location });
    expect(checkTownV2(map, plan, input)).toEqual([]);
    expect(map.homeBuilding).toBeNull();
    expect(map.districts[map.district[map.start] as number]?.id).toBe(5);
  });

  it("plans a hidden place not found yet with the others, and dresses it as the ordinary building it looks like (G2)", () => {
    const loc = (location: TownPlacesView["location"], kind_key: string, hood: number) => ({
      location: { location, kind_key, name: "", neighborhood: hood, neighborhood_name: "" },
      actions: [],
      late_night: [],
      services: [],
      verbs: [],
      here: false,
    });
    const base = {
      municipality: "Ashford",
      location: { type: "street" as const, neighborhood: 1 },
      home_neighborhood: null,
      character: null,
    };
    const hood = { id: 1, name: "Centre", kind: "core", is_home: false, in_ward: false, ward_number: 1, top_concern_key: null, concern_knowledge: { level: "unknown" as const, as_of: null, stale: false, lead: null } };
    const before: TownPlacesView = {
      ...base,
      neighborhoods: [{ ...hood, spots: [loc({ type: "street", neighborhood: 1 }, "streets", 1), loc({ type: "place", place: 7 }, "town_hall", 1)] }],
      hidden: [{ place: 30, neighborhood: 1, kind_key: "back_room", looks_like: "shop" }],
      found: [],
    };
    const after: TownPlacesView = {
      ...base,
      neighborhoods: [{ ...hood, spots: [...(before.neighborhoods[0]?.spots ?? []), loc({ type: "place", place: 30 }, "back_room", 1)] }],
      hidden: [],
      found: [],
    };
    const a = townInputFromView(before);
    const b = townInputFromView(after);
    // The same places either way: finding it moves nothing.
    expect(a.places).toEqual(b.places);
    expect(a.hidden).toEqual([{ place: 30, looksLike: "shop" }]);
    expect(b.hidden).toEqual([]);
    const geo = geoFromInput(a);
    const hiddenMap = layoutTownV2(a, geo, 3, { home: null, location: a.location, hidden: a.hidden ?? [] });
    const foundMap = layoutTownV2(b, geo, 3, { home: null, location: b.location, hidden: [] });
    expect(buildingOfPlace(hiddenMap.map, 30)).toBeNull();
    const found = buildingOfPlace(foundMap.map, 30);
    expect(found?.kind).toBe("back_room");
    const plain = hiddenMap.map.buildings.find((x) => x.x === found?.x && x.y === found?.y);
    expect(plain).toMatchObject({ place: null, kind: "shop", name: "", landmark: false });
    // Every other building is the same.
    const others = (m: typeof foundMap.map) => m.buildings.filter((x) => x.x !== found?.x || x.y !== found?.y);
    expect(others(hiddenMap.map)).toEqual(others(foundMap.map));

    // Found, the engine sends it in `found` too: the same walls, with the place behind its door.
    const known: TownPlacesView = { ...after, found: [{ place: 30, neighborhood: 1, kind_key: "back_room", looks_like: "shop" }] };
    const c = townInputFromView(known);
    expect(c.places).toEqual(a.places);
    expect(c.hidden).toEqual([{ place: 30, looksLike: "shop", found: true }]);
    const knownMap = layoutTownV2(c, geo, 3, { home: null, location: c.location, hidden: c.hidden ?? [] });
    expect(buildingOfPlace(knownMap.map, 30)).toMatchObject({ place: 30, kind: "back_room", look: "shop", x: found?.x, y: found?.y });
    expect(others(knownMap.map)).toEqual(others(foundMap.map));
  });
});
