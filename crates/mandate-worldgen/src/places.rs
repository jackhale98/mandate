//! Points of interest per municipality (DATA_MODEL §1). Every hub POI is a
//! Place; organisations attach to them in later milestones.

use mandate_content::{ContentBundle, HiddenPlaceDef};
use mandate_core::rng::keyed;
use mandate_core::{SimRng, Stream};
use mandate_sim::world::{
    GeoProfile, NeighborhoodKind, Place, PlaceId, PlaceKind, PlaceStatus, SettlementClass, World,
};

pub struct PlacePlan {
    pub kind: PlaceKind,
    /// Preferred neighbourhood kind (falls back to the core).
    pub area: NeighborhoodKind,
    pub name: String,
}

const PAPERS: [&str; 6] = [
    "Courier",
    "Herald",
    "Gazette",
    "Post",
    "Ledger",
    "Chronicle",
];

pub struct Ctx<'a> {
    pub muni_name: &'a str,
    pub class: SettlementClass,
    pub geo: &'a GeoProfile,
    pub port: bool,
    pub industrial: bool,
    pub regional_capital: bool,
    pub national_capital: bool,
    pub given_names: &'a [String],
}

pub fn plan(rng: &mut SimRng, c: &Ctx<'_>) -> Vec<PlacePlan> {
    use NeighborhoodKind as A;
    use PlaceKind as K;
    let big = matches!(c.class, SettlementClass::Metro | SettlementClass::City);
    let mut out = Vec::new();
    let mut add = |kind, area, name: String| out.push(PlacePlan { kind, area, name });
    add(K::TownHall, A::Core, String::new());
    add(K::CouncilChamber, A::Core, String::new());
    // The player's party keeps a local office in every town (DEC-079): no draw.
    add(K::PartyOffice, A::Core, String::new());
    let diner = rng
        .pick(c.given_names)
        .cloned()
        .unwrap_or_else(|| "Corner".into());
    add(K::Diner, A::Core, format!("{diner}'s"));
    add(K::Market, A::Core, String::new());
    add(K::School, A::Suburb, String::new());
    add(K::Clinic, A::Inner, String::new());
    add(K::CommunityCentre, A::Suburb, String::new());
    add(K::Park, A::Inner, String::new());
    if c.class != SettlementClass::Rural {
        let paper = rng.pick(&PAPERS).copied().unwrap_or("Post");
        add(
            K::NewsOffice,
            A::Core,
            format!("The {} {paper}", c.muni_name),
        );
        add(K::BusinessAssociation, A::Core, String::new());
    }
    if c.industrial || big {
        add(K::UnionHall, A::Industrial, String::new());
    }
    if c.industrial {
        add(K::Factory, A::Industrial, String::new());
    }
    if c.port {
        add(K::Port, A::Waterfront, String::new());
    }
    if c.geo.fertility > 0.45 && !big {
        add(K::Farm, A::Rural, String::new());
    }
    // What the ground gives (a mine, a quarry, an oil field) depends on the
    // town's industries: `economy::plants::found_works` founds it (DEC-119).
    if c.geo.timber > 0.5 {
        add(K::Mill, A::Rural, String::new());
    }
    if c.geo.scenic > 0.45 || big {
        add(K::Hotel, A::Waterfront, String::new());
    }
    if big && (c.class == SettlementClass::Metro || rng.chance(0.5)) {
        add(K::University, A::Inner, String::new());
    }
    if c.class == SettlementClass::Metro {
        add(K::TechCampus, A::Suburb, String::new());
    }
    if c.regional_capital {
        add(K::RegionalAssembly, A::Core, String::new());
    }
    if c.national_capital {
        add(K::Parliament, A::Core, String::new());
        add(K::ExecutiveResidence, A::Inner, String::new());
    }
    out
}

/// The kind of district a works of this kind stands in (as `plan` puts the
/// first): a factory in the industrial district; a mill, a farm and a works
/// that digs or drills in the countryside. `None` for every other kind, the port among them (a
/// town has one harbour): worldgen opens no second one (DEC-110 I2). The
/// engine's rule, which a works opened on a new plot in a run reads too (I3).
pub fn works_area(kind: PlaceKind) -> Option<NeighborhoodKind> {
    mandate_sim::economy::plants::works_area(kind)
}

/// A neighbourhood kind as content names it (`NEIGHBORHOOD_KINDS`).
fn hood_key(k: NeighborhoodKind) -> &'static str {
    match k {
        NeighborhoodKind::Core => "core",
        NeighborhoodKind::Inner => "inner",
        NeighborhoodKind::Waterfront => "waterfront",
        NeighborhoodKind::Industrial => "industrial",
        NeighborhoodKind::Suburb => "suburb",
        NeighborhoodKind::Rural => "rural",
    }
}

/// Hidden places (DEC-090 D7, TOWN_GENERATION §11, M6 G2): for each town,
/// each hidden kind of the place registry (registry order) stands in the
/// first neighbourhood of its `hoods` the town has, when a keyed draw (by
/// town and kind) falls under its `chance`. They are appended after every
/// other place, the works' among them, so no place id moves; they have no
/// proper name (talk and the views name them by kind).
pub fn hidden(world: &mut World, content: &ContentBundle, seed: u64) {
    let kinds: Vec<(u64, PlaceKind, &HiddenPlaceDef)> = content
        .places
        .iter()
        .enumerate()
        .filter_map(|(i, d)| Some((i as u64, PlaceKind::from_key(&d.key)?, d.hidden.as_ref()?)))
        .collect();
    for m in 0..world.municipalities.len() {
        for (i, kind, h) in &kinds {
            let mu = &world.municipalities[m];
            let hood = h.hoods.iter().find_map(|want| {
                mu.neighborhoods.iter().copied().find(|n| {
                    world
                        .neighborhoods
                        .get(n.index())
                        .is_some_and(|x| hood_key(x.kind) == want)
                })
            });
            let Some(hood) = hood else { continue };
            if h.chance < 1.0
                && !keyed(seed, Stream::Worldgen, &[0x4849_4444, m as u64, *i]).chance(h.chance)
            {
                continue;
            }
            let Ok(raw) = u32::try_from(world.places.len()) else {
                return;
            };
            let id = PlaceId(raw);
            world.places.push(Place {
                id,
                kind: *kind,
                municipality: mu.id,
                neighborhood: hood,
                name: String::new(),
                status: PlaceStatus::Open,
                opened: None,
            });
            world.municipalities[m].places.push(id);
        }
    }
}
