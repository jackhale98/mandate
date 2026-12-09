// Going to a place from a list (M6 note 6; DEC-088, amended 2026-12-09:
// walking first). In the default mode with the street shown, a list's "Go"
// is the action walk (brisk, skippable: the Walking card) and the player goes
// in on arrival: the room when the street can draw it, else the panel. In
// quick mode (DEC-051, DEC-088), or without the street, the player is there
// at once and the panel opens. Against the engine's own view of the news
// office (fixtures/places.json).
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { PlacePanelView } from "../engine/protocol/PlacePanelView";
import type { PocketView } from "../engine/protocol/PocketView";
import type { TownPlacesView } from "../engine/protocol/TownPlacesView";
import { useGame } from "../state/gameStore";
import { enterable } from "./recipes";
import places from "./fixtures/places.json";

const request = vi.fn();
vi.mock("../engine/client", async (original) => ({
  ...(await original<typeof import("../engine/client")>()),
  engine: () => ({ request }),
}));

const news = (places as unknown as Record<string, PlacePanelView>).news_office as PlacePanelView;
const office = news.location.location;
const plain: PlacePanelView = { ...news, interior: null };
const streets = { type: "street" as const, neighborhood: 98 };
const east = { type: "street" as const, neighborhood: 99 };
// The town as the walk's card names it: the news office and the centre's streets.
const town = {
  municipality: "Mireenwick",
  location: streets,
  home_neighborhood: 98,
  neighborhoods: [{ id: 98, name: "Mireenwick", spots: [{ location: news.location }, { location: { ...news.location, location: streets, kind_key: "streets", name: "" } }] },
    { id: 99, name: "Eastgate", spots: [{ location: { ...news.location, location: east, kind_key: "streets", name: "", neighborhood: 99, neighborhood_name: "Eastgate" } }] },
  ],
} as unknown as TownPlacesView;
// The player stands on the centre's streets (not at the office).
const away = { location: { ...news.location, location: streets, kind_key: "streets", name: "" } } as unknown as PocketView;

function setup(over: Partial<ReturnType<typeof useGame.getState>> = {}) {
  request.mockReset();
  request.mockImplementation(async () => ({ kind: "place", payload: news }));
  useGame.getState().setStreetWalks(true, { seed: 7, canEnter: enterable });
  useGame.setState({ town, pocket: away, quickMode: false, walking: null, interior: null, interiorPlace: null, openPlace: null, place: null, pocketOpen: true, pocketDocked: false, busy: false, run: null, ...over });
}

describe("visit (a list's Go, the town map)", () => {
  beforeEach(() => setup());

  it("walks briskly with the Walking card, the sheets down; arriving goes into the room", async () => {
    const going = useGame.getState().visit(office);
    const s = useGame.getState();
    expect(s.walking?.location).toEqual(office);
    expect(s.pocketOpen).toBe(false);
    expect(s.openPlace).toBeNull();
    expect(s.interior).toBeNull();
    // The street reports arrival (or the player skips the card).
    s.arrived();
    await going;
    expect(useGame.getState().walking).toBeNull();
    expect(useGame.getState().interior?.recipe).toBe("interior.news_office");
    expect(useGame.getState().interior?.townSeed).toBe(7);
  });

  it("a skipped walk arrives the same way; a place with no room opens its panel", async () => {
    request.mockImplementation(async () => ({ kind: "place", payload: plain }));
    const going = useGame.getState().visit(office);
    useGame.getState().skipWalk();
    await going;
    expect(useGame.getState().interior).toBeNull();
    expect(useGame.getState().openPlace).toEqual(office);
  });

  it("a newer walk takes over: the first one's arrival does nothing", async () => {
    const first = useGame.getState().visit(office);
    const second = useGame.getState().visit(east);
    expect(useGame.getState().walking?.location).toEqual(east);
    useGame.getState().arrived();
    await second;
    await Promise.race([first, new Promise((r) => setTimeout(r, 10))]);
    expect(useGame.getState().interior).toBeNull();
    expect(useGame.getState().openPlace).toEqual(east);
  });

  it("runs `then` on arrival (a conversation, a scene)", async () => {
    const then = vi.fn();
    const going = useGame.getState().visit(office, then);
    expect(then).not.toHaveBeenCalled();
    useGame.getState().arrived();
    await going;
    expect(then).toHaveBeenCalledTimes(1);
  });

  it("quick mode, or no street: there at once, and the panel (no walk, no room)", async () => {
    setup({ quickMode: true });
    await useGame.getState().visit(office);
    expect(useGame.getState().walking).toBeNull();
    expect(useGame.getState().interior).toBeNull();
    expect(useGame.getState().openPlace).toEqual(office);

    setup();
    useGame.getState().setStreetWalks(false);
    await useGame.getState().visit(office);
    expect(useGame.getState().walking).toBeNull();
    expect(useGame.getState().openPlace).toEqual(office);
  });

  it("already inside: nothing to walk, the room stays", async () => {
    if (office.type !== "place") throw new Error("a place");
    setup({ pocket: { location: news.location } as unknown as PocketView, interior: { location: office, place: office.place, recipe: "interior.news_office", townSeed: 1, id: 1 } });
    await useGame.getState().goInto(office);
    expect(useGame.getState().walking).toBeNull();
    expect(useGame.getState().interior?.place).toBe(office.place);
    expect(request).not.toHaveBeenCalled();
  });
});

describe("walkIn (arriving at the door)", () => {
  beforeEach(() => setup({ pocket: { location: news.location } as unknown as PocketView }));

  it("enters the room when the view carries one the client can draw, else opens the panel", async () => {
    await useGame.getState().walkIn(office, 7, enterable);
    expect(useGame.getState().interior?.recipe).toBe("interior.news_office");
    expect(useGame.getState().openPlace).toBeNull();
    useGame.setState({ interior: null, interiorPlace: null });
    request.mockImplementation(async () => ({ kind: "place", payload: plain }));
    await useGame.getState().walkIn(office, 7, enterable);
    expect(useGame.getState().interior).toBeNull();
    expect(useGame.getState().openPlace).toEqual(office);
  });

  it("quick mode is fully quick: a door opens the panel, not the room", async () => {
    useGame.setState({ quickMode: true });
    await useGame.getState().walkIn(office, 7, enterable);
    expect(useGame.getState().interior).toBeNull();
    expect(useGame.getState().openPlace).toEqual(office);
  });
});
