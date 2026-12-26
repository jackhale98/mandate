// How people dress for their work (round 10). A look is drawn from one number
// (`lookFromSeed`): its low bits are the person (body, face, hair, taste), its
// high bits what their work has them wear and whether they have gone grey. So
// the same person keeps the same face whatever they do: only clothes follow
// the work, and only grey hair their age (the independence rule,
// PIXEL_ART_TOOL.md §3.3). Small on purpose: the game's first bundle
// reads it without the art.

/** The dress codes, in code order. Only ever add at the end: a code is part of a look's number. */
export const DRESS = ["any", "office", "chain", "nurse", "doctor", "school", "shop", "diner", "farm", "grounds", "works", "steward", "press", "faith", "student", "tech", "retired", "harbour", "hotel"] as const;
export type Dress = (typeof DRESS)[number];

/** Bits of a look's number that are the person. */
export const PERSON_BITS = 20;
export const PERSONS = 2 ** PERSON_BITS;

/** What each role wears, by the engine's role key (an office's is its constitution id, DEC-098). Anyone else with an office, or standing for one, dresses for one; the rest dress as they like. */
const BY_ROLE: Readonly<Record<string, Dress>> = {
  "role-mayor": "chain",
  "occupation-business_leader": "office",
  "occupation-party_chair": "office",
  "occupation-nurse": "nurse",
  "occupation-gp": "doctor",
  "occupation-teacher": "school",
  "occupation-head_teacher": "school",
  "occupation-dean": "school",
  "occupation-shopkeeper": "shop",
  "occupation-diner_owner": "diner",
  "occupation-farmer": "farm",
  "occupation-farmhand": "farm",
  "occupation-park_keeper": "grounds",
  "occupation-works_hand": "works",
  "occupation-plant_manager": "works",
  "occupation-shop_steward": "steward",
  "occupation-union_steward": "steward",
  "occupation-organiser": "steward",
  "occupation-journalist": "press",
  "occupation-editor": "press",
  "occupation-clergy": "faith",
  "occupation-student": "student",
  "occupation-software_engineer": "tech",
  "occupation-tech_founder": "tech",
  "occupation-retiree": "retired",
  "occupation-harbourmaster": "harbour",
  "occupation-hotel_manager": "hotel",
};

export const dressOf = (role: string | null | undefined): Dress => (role ? (BY_ROLE[role] ?? (role.startsWith("role-") && role !== "role-private" ? "office" : "any")) : "any");

/**
 * The number of a person (any integer) dressed for `dress`; `elder`: whether
 * they are of an age to have gone grey, where it is known (else it is one of
 * the things their own number draws).
 */
export const lookNumber = (person: number, dress: Dress = "any", elder?: boolean): number =>
  (DRESS.indexOf(dress) * 4 + (elder === undefined ? 0 : elder ? 2 : 1)) * PERSONS + ((person >>> 0) % PERSONS);

/** What a look's number has them wear. */
export const dressIn = (n: number): Dress => DRESS[Math.floor((n >>> 0) / PERSONS / 4)] ?? "any";

/** Whether a look's number says they have gone grey (null: it does not say). */
export const elderIn = (n: number): boolean | null => [null, false, true, null][Math.floor((n >>> 0) / PERSONS) % 4] ?? null;
