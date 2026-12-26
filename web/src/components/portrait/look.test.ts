// A person's look: the same face everywhere for a whole run, clothes that
// follow their work, grey hair that follows their age, and other people in
// another run.
import { lookFromSeed, type Look } from "../../../../tools/pixelkit/art/mandate/characters";
import { DRESS, dressIn, dressOf, PERSONS } from "../../../../tools/pixelkit/art/mandate/dress";
import { englishTranslator } from "../../i18n/englishLocale";
import { extraLook, keepLook, lookOf, resetLooks, setLookRun, type Seen } from "./look";

const who = (over: Partial<Seen> = {}): Seen => ({ id: 7, ambient_slot: null, role_key: "role-private", elder: false, ...over });
const face = (l: Look) => [l.build, l.height, l.skin, l.hair, l.head, l.brows, l.mouth, l.cheeks, l.glasses];

describe("a person's look", () => {
  beforeEach(() => resetLooks());

  it("keeps the face and changes the clothes when their work changes", () => {
    const before = lookOf(who({ role_key: "occupation-nurse" }));
    const after = lookOf(who({ role_key: "role-mayor" }));
    expect(before).not.toBe(after);
    expect(before % PERSONS).toBe(after % PERSONS);
    const [ward, chain] = [lookFromSeed(before), lookFromSeed(after)];
    expect(face(ward)).toEqual(face(chain));
    expect(ward.top).toBe("scrubs");
    expect([chain.top, chain.neck]).toEqual(["suit", "chain"]);
  });

  it("goes grey with the engine's word for their age, whatever they do, and never without it", () => {
    for (let id = 0; id < 60; id++) {
      for (const role_key of ["role-councillor", "occupation-student", "occupation-retiree"]) {
        expect(lookFromSeed(lookOf(who({ id, role_key, elder: true }))).hairColour, `${id} ${role_key}`).toMatch(/grey|white/);
        expect(lookFromSeed(lookOf(who({ id, role_key, elder: false }))).hairColour, `${id} ${role_key}`).not.toMatch(/grey|white/);
      }
    }
  });

  it("is another face in another run, and the same one again in the same run", () => {
    setLookRun("1");
    const one = lookOf(who());
    keepLook("c40", lookOf(who({ id: null, ambient_slot: 2 })));
    const met = lookOf(who({ id: 40 }));
    setLookRun("2");
    expect(lookOf(who())).not.toBe(one);
    expect(lookOf(who({ id: 40 })), "nobody is met in a new run").not.toBe(met);
    setLookRun("1");
    expect(lookOf(who())).toBe(one);
  });

  it("gives a town of strangers no twins to speak of", () => {
    // 200 people in each of 20 runs: with a million faces a run almost never holds a pair (it had about 20 when there were 997).
    let twins = 0;
    for (let run = 0; run < 20; run++) {
      setLookRun(String(run));
      const faces = new Set(Array.from({ length: 200 }, (_, id) => lookOf(who({ id })) % PERSONS));
      twins += 200 - faces.size;
    }
    expect(twins).toBeLessThanOrEqual(3);
  });

  it("dresses every role the game names in a code of its own or their own taste, never in an unknown one", () => {
    const tr = englishTranslator();
    for (const role of ["role-mayor", "role-councillor", "occupation-gp", "occupation-diner_owner", "occupation-works_hand"]) {
      expect(tr.t(role), role).not.toBe(role);
      expect(dressOf(role), role).not.toBe("any");
    }
    expect(dressOf("occupation-resident")).toBe("any");
    expect(dressOf(null)).toBe("any");
    for (const d of DRESS) expect(dressIn(DRESS.indexOf(d) * 4 * PERSONS + 5)).toBe(d);
    expect(dressIn(extraLook("room:x"))).toBe("any");
  });
});
