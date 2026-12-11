import type { LocationView } from "../engine/protocol/LocationView";
import type { TownPlacesView } from "../engine/protocol/TownPlacesView";
import { englishTranslator } from "../i18n/englishLocale";
import { placeName, signName } from "./labels";

const tr = englishTranslator();

function plant(place: number, name_key: string | undefined, name_args: Record<string, string> = {}): LocationView {
  return {
    location: { type: "place", place },
    kind_key: "factory",
    name: "",
    neighborhood: 1,
    neighborhood_name: "Quarryrow",
    ...(name_key ? { name_key, name_args } : {}),
  };
}

describe("place labels", () => {
  it("names two works of one kind by their own names, as the engine keys them, not both by their kind", () => {
    const a = placeName(tr, plant(148, "place-plant-place", { stem: "Kesbridge", works_key: "works-cannery" }));
    const b = placeName(tr, plant(563, "place-plant-family", { stem: "Hartley", works_key: "works-foundry" }));
    expect(a).toBe("Kesbridge cannery");
    expect(b).toBe("Hartley’s foundry");
    expect(placeName(tr, plant(9, "place-plant-old", { works_key: "works-foundry" }))).toBe("Old foundry");
    // A place with no name and no key reads as its kind.
    expect(placeName(tr, plant(10, undefined))).toBe(tr.t("place-factory"));
  });

  it("signs a building in the street with its place's own name from the town's list", () => {
    const loc = plant(148, "place-plant-place", { stem: "Kesbridge", works_key: "works-cannery" });
    const town = {
      neighborhoods: [{ spots: [{ location: loc }] }],
    } as unknown as TownPlacesView;
    expect(signName(tr, town, { place: 148, name: "", kind: "factory" })).toBe("Kesbridge cannery");
    expect(signName(tr, town, { place: 7, name: "", kind: "diner" })).toBe(tr.t("place-diner"));
    expect(signName(tr, town, { place: 8, name: "Rook's", kind: "diner" })).toBe("Rook's");
  });
});
