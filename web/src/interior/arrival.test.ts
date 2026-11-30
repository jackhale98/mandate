// Going to a place from a list (M6 note 6): a place with a room is walked to
// in the street and entered on arrival; in quick mode (DEC-051, DEC-088),
// without the street, or for a place with no room, its panel opens as
// before (`visit`). Against the engine's own view of the news office
// (fixtures/places.json).
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { LocationDto } from "../engine/protocol/LocationDto";
import type { PlacePanelView } from "../engine/protocol/PlacePanelView";
import type { PocketView } from "../engine/protocol/PocketView";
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

const visit = vi.fn(async (_: LocationDto) => {});
function setup(over: Partial<ReturnType<typeof useGame.getState>> = {}) {
  request.mockReset();
  visit.mockClear();
  request.mockImplementation(async () => ({ kind: "place", payload: news }));
  useGame.setState({ visit, streetWalks: true, quickMode: false, streetWalk: null, interior: null, interiorPlace: null, openPlace: null, pocketOpen: true, pocketDocked: false, ...over });
}

describe("goInto (the Places tab, an event's Go)", () => {
  beforeEach(() => setup());

  it("walks to a place with a room in the street, the sheets down; arriving goes in", async () => {
    await useGame.getState().goInto(office, enterable);
    const s = useGame.getState();
    expect(s.streetWalk?.location).toEqual(office);
    expect(s.pocketOpen).toBe(false);
    expect(s.openPlace).toBeNull();
    expect(visit).not.toHaveBeenCalled();
    // A second request is a new walk.
    const first = s.streetWalk?.id ?? 0;
    await useGame.getState().goInto(office, enterable);
    expect(useGame.getState().streetWalk?.id).toBeGreaterThan(first);
  });

  it("keeps the panel path in quick mode, without the street, and for a place with no room", async () => {
    setup({ quickMode: true });
    await useGame.getState().goInto(office, enterable);
    expect(visit).toHaveBeenCalledWith(office);
    expect(useGame.getState().streetWalk).toBeNull();

    setup({ streetWalks: false });
    await useGame.getState().goInto(office, enterable);
    expect(visit).toHaveBeenCalledTimes(1);

    setup();
    request.mockImplementation(async () => ({ kind: "place", payload: plain }));
    await useGame.getState().goInto(office, enterable);
    expect(visit).toHaveBeenCalledTimes(1);
    expect(useGame.getState().streetWalk).toBeNull();

    // Streets are not entered.
    setup();
    await useGame.getState().goInto({ type: "street", neighborhood: 0 }, enterable);
    expect(visit).toHaveBeenCalledTimes(1);
  });

  it("already inside: nothing to walk", async () => {
    if (office.type !== "place") throw new Error("a place");
    setup({ interior: { location: office, place: office.place, recipe: "interior.news_office", townSeed: 1, id: 1 } });
    await useGame.getState().goInto(office, enterable);
    expect(useGame.getState().streetWalk).toBeNull();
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
});
