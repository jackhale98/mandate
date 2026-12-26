// Interior parts of art round 11 (owner, 2026-12-26: "generate indoors for
// the places that are missing them like the market"): what the market hall,
// the hotel, the university, the tech campus, the galleries of the assembly
// and parliament, the back room and the executive residence need beyond the
// 82 parts the first eleven rooms share. Same legend, scale and rules as
// ./interiorsParts, which lists them with its own.
import type { PartDef } from "./interiorsParts";

/** `n` copies of a row's repeat, cut to `w`. */
const rep = (unit: string, w: number) => unit.repeat(Math.ceil(w / unit.length)).slice(0, w);
const lines = (...rows: string[]) => rows.join("\n");

/** A market stall's awning: broad stripes, a scalloped edge (three tiles wide). */
const AWNING_W = 48;
const stripe = (a: string, b: string) => rep(a.repeat(6) + b.repeat(6), AWNING_W);
const scallop = (cut: number, a: string, b: string) => rep(`${".".repeat(cut)}${a.repeat(6 - 2 * cut)}${".".repeat(cut)}${".".repeat(cut)}${b.repeat(6 - 2 * cut)}${".".repeat(cut)}`, AWNING_W);
const flags = (cut: number) => rep(["a", "c", "e", "x"].map((ch) => `${".".repeat(cut)}${ch.repeat(6 - 2 * cut)}${".".repeat(cut)}..`).join(""), AWNING_W);

export const PARTS_R11: readonly PartDef[] = [
  // ---- the market hall
  {
    id: "stall_awning",
    kind: "wall",
    desc: "a stall's striped awning on its iron rail, three tiles wide, the edge cut in scallops",
    grid: lines("i".repeat(AWNING_W), stripe("r", "c"), stripe("r", "c"), stripe("a", "c"), stripe("a", "c"), stripe("a", "c"), stripe("a", "c"), stripe("a", "c"), stripe("A", "C"), stripe("a", "c"), scallop(1, "a", "c"), scallop(2, "A", "C")),
  },
  {
    id: "bunting",
    kind: "wall",
    desc: "a string of paper flags across the hall",
    grid: lines("i".repeat(AWNING_W), flags(0), flags(0), flags(1), flags(1), flags(2), flags(2)),
  },
  {
    id: "stall",
    kind: "furniture",
    foot: [1, 1],
    desc: "a trestle stall: a board top, a cloth hung to the ground in folds",
    strip: {
      dir: "h",
      start: `
        .kkkkkkkkkkkkkkk
        kwwwwwwwwwwwwwww
        kwwwwwwwwwwwwwww
        wwwwwwwwwwwwwwww
        WWWWWWWWWWWWWWWW
        ffffffffffffffff
        eeeeeeeeeeeeeeee
        eeeEeeeeEeeeeEee
        eeeEeeeeEeeeeEee
        eeeEeeeeEeeeeEee
        eeeEeeeeEeeeeEee
        eeeEeeeeEeeeeEee
        eeEEeeeEEeeeEEee
        EEEEEEEEEEEEEEEE
        .Ww.............`,
      mid: `
        kkkkkkkkkkkkkkkk
        wwwwwwwwwwwwwwww
        wwwwwwwwwwwwwwww
        wwwwwwwwwwwwwwww
        WWWWWWWWWWWWWWWW
        ffffffffffffffff
        eeeeeeeeeeeeeeee
        eeEeeeeEeeeeeEee
        eeEeeeeEeeeeeEee
        eeEeeeeEeeeeeEee
        eeEeeeeEeeeeeEee
        eeEeeeeEeeeeeEee
        eEEeeeEEeeeeEEee
        EEEEEEEEEEEEEEEE
        ................`,
      end: `
        kkkkkkkkkkkkkkk.
        wwwwwwwwwwwwwwwW
        wwwwwwwwwwwwwwwW
        wwwwwwwwwwwwwwwW
        WWWWWWWWWWWWWWWW
        ffffffffffffffff
        eeeeeeeeeeeeeeeE
        eeEeeeeEeeeeEeeE
        eeEeeeeEeeeeEeeE
        eeEeeeeEeeeeEeeE
        eeEeeeeEeeeeEeeE
        eeEeeeeEeeeeEeeE
        eEEeeeEEeeeEEeeE
        EEEEEEEEEEEEEEEE
        .............wW.`,
    },
  },
  {
    id: "crate_fruit",
    kind: "top",
    rest: 5,
    desc: "a tilted crate of oranges and lemons",
    grid: `
      ..xx..xx..YY..
      .xxxFxxxFYYYR.
      xxFxxxFxYYRYYR
      xFxxFxxxFYYRYR
      kkkkkkkkkkkkkk
      wwWwwwwwwwwWww
      WWWWWWWWWWWWWW`,
  },
  {
    id: "crate_greens",
    kind: "top",
    rest: 5,
    desc: "a tilted crate of cabbages and carrots",
    grid: `
      ..jj...jj..g..
      .jggj.jggj.jg.
      jggGgjggGgxgxg
      gGggGgGggGxxxx
      kkkkkkkkkkkkkk
      wwWwwwwwwwwWww
      WWWWWWWWWWWWWW`,
  },
  {
    id: "loaves",
    kind: "top",
    rest: 5,
    desc: "loaves in a flat basket",
    grid: `
      ...YYY...YYY..
      ..YYRYY.YRYYY.
      .YYRYYYYYYRYY.
      .YRYYRYYYRYYR.
      kWkWkWkWkWkWkW
      WkWkWkWkWkWkWk`,
  },
  {
    id: "fish_tray",
    kind: "top",
    rest: 5,
    desc: "fish on crushed ice in a steel tray",
    grid: `
      ..NN.c.NN.cN..
      .cnnnMcNnnnMN.
      NnonnnMnonnnMN
      cNMMMNcNMMMNcN
      nnnnnnnnnnnnnn
      MMMMMMMMMMMMMM`,
  },
  {
    id: "scales",
    kind: "top",
    rest: 4,
    desc: "a shop scale: a steel pan over a round dial",
    grid: `
      NNNNNNNNNN
      .MnnnnnnM.
      ...MnnM...
      ..aaaaaa..
      .aaccccaa.
      .accOccca.
      .acccOcca.
      .aaccccaa.
      .AAAAAAAA.`,
  },
  {
    id: "flower_buckets",
    kind: "furniture",
    foot: [1, 1],
    desc: "cut flowers in steel buckets",
    grid: `
      ..xx......rr....
      .xFFx..h..raar..
      .xFFx.hBh.raar..
      ..xx..hBh..rr...
      ..gg...h...gg...
      .gggg.ggg.gggg..
      .gGggggGggggGg..
      ..gGggggggGgg...
      ...GGggGggGG....
      ....GG.GG.GG....
      .nnnnnnnnnnnnn..
      .nmmmmMnmmmmmM..
      .nmmmmMnmmmmmM..
      ..mmmM..mmmmM...
      ..mmmM..mmmmM...
      ..MMMM..MMMMM...`,
  },
  {
    id: "sacks",
    kind: "furniture",
    foot: [1, 1],
    desc: "sacks of potatoes, one rolled open",
    grid: `
      ...pp.pp........
      ..tppPppPt......
      .tpPppPppPt.....
      .tttttttttS..t..
      .sSsssssSsS.tsS.
      ..ssssssssS..S..
      .tssssssssStssS.
      .tsssssssssSssS.
      .tssSssssssSssSS
      .tssSsssssSSssSS
      .tssssssssSSssSS
      .tsssssssSSSsSSS
      ..SSSSSSSSS.SSS.`,
  },
  // ---- the hotel
  {
    id: "sofa",
    kind: "seat",
    foot: [1, 1],
    sit: 9,
    front: 11,
    desc: "a deep sofa with rolled arms, facing the room",
    strip: {
      dir: "h",
      start: `
        ...vvvvvvvvvvvvv
        ..vuuuuuuuuuuuuu
        ..uuuuuuuuuuuuuu
        ..uuuuuuuuUuuuuu
        .vvuuuuuuuuuuuuu
        vuuUuuuuuuuuuuuu
        vuuUuuuuuuuuuuuu
        vuuUUUUUUUUUUUUU
        vuuUvvvvvvvvvvvv
        vuuUuuuuuuuuuuuu
        vuuUuuuuuuuuuuuu
        uuuUUUUUUUUUUUUU
        uuuUuuuuuuuuuuuu
        UUUUUUUUUUUUUUUU
        .WW.............`,
      mid: `
        vvvvvvvvvvvvvvvv
        uuuuuuuuuuuuuuuu
        uuuuuuuuuuuuuuuu
        uuuuUuuuuuuUuuuu
        uuuuuuuuuuuuuuuu
        uuuuuuuuuuuuuuuu
        uuuuuuuuuuuuuuuu
        UUUUUUUUUUUUUUUU
        Uvvvvvvvvvvvvvvv
        Uuuuuuuuuuuuuuuu
        Uuuuuuuuuuuuuuuu
        UUUUUUUUUUUUUUUU
        uuuuuuuuuuuuuuuu
        UUUUUUUUUUUUUUUU
        ................`,
      end: `
        vvvvvvvvvvvvv...
        uuuuuuuuuuuuuU..
        uuuuuuuuuuuuuU..
        uuuuuUuuuuuuuU..
        uuuuuuuuuuuuuvv.
        uuuuuuuuuuuuUuuU
        uuuuuuuuuuuuUuuU
        UUUUUUUUUUUUUuuU
        UvvvvvvvvvvvUuuU
        UuuuuuuuuuuuUuuU
        UuuuuuuuuuuuUuuU
        UUUUUUUUUUUUUuuU
        uuuuuuuuuuuuUuuU
        UUUUUUUUUUUUUUUU
        .............WW.`,
    },
  },
  {
    id: "key_rack",
    kind: "wall",
    desc: "a pigeonhole rack of room keys and letters behind the desk",
    grid: `
      kkkkkkkkkkkkkkkkkkkkkkkkk
      kWWWWWkWWWWWkWWWWWkWWWWWk
      kWWBWWkWccWWkWWBWWkWWBWWk
      kWWbWWkWcCWWkWWbWWkWWbWWk
      kWWhWWkWWWWWkWWhWWkWWhWWk
      kkkkkkkkkkkkkkkkkkkkkkkkk
      kWWWWWkWWWWWkWWWWWkWWWWWk
      kWWBWWkWWBWWkWccWWkWWWWWk
      kWWbWWkWWbWWkWcCWWkWWWWWk
      kWWhWWkWWhWWkWWWWWkWWWWWk
      kkkkkkkkkkkkkkkkkkkkkkkkk
      kWWWWWkWWWWWkWWWWWkWWWWWk
      kWccWWkWWBWWkWWWWWkWWBWWk
      kWcCWWkWWbWWkWWWWWkWWbWWk
      kWWWWWkWWhWWkWWWWWkWWhWWk
      kkkkkkkkkkkkkkkkkkkkkkkkk`,
  },
  {
    id: "lift",
    kind: "wall",
    lit: "l",
    desc: "a lift: brass doors in a stone surround, the floor dial over them",
    grid: `
      .......bbbbbb.......
      .....bbccccccbb.....
      ....bccccOcccccb....
      ....bcccccOccccb....
      tttttttttttttttttttt
      tsssssssssssssssssss
      tsTTTTTTTTTTTTTTTTsS
      tsTBhBBBBbbBhBBBbTsS
      tsTBhBBBBbbBhBBBbTsS
      tsTBhbbbBbbBhbbbbTsS
      tsTBhbBBBbbBhbBBbTsS
      tsTBhbBBBbbBhbBBbTsS
      tsTBhbBBBbbBhbBBbTsS
      tsTBhbBBBbbBhbBBbTsS
      tsTBhbbbBbbBhbbbbTsS
      tsTBhBBBBbbBhBBBbTsl
      tsTBhBBBBbbBhBBBbTsS
      tsTBhbbbBbbBhbbbbTsS
      tsTBhbBBBbbBhbBBbTsS
      tsTBhbBBBbbBhbBBbTsS
      tsTBhbBBBbbBhbBBbTsS
      tsTBhbbbBbbBhbbbbTsS
      tsTBhBBBBbbBhBBBbTsS
      tsTBhBBBBbbBhBBBbTsS
      tsTBBBBBBbbBBBBBbTsS
      tsTTTTTTTTTTTTTTTTsS`,
  },
  {
    id: "chandelier",
    kind: "wall",
    lit: "Ll",
    desc: "a brass chandelier of six candle lamps on its chain",
    grid: `
      ............b............
      ............B............
      ............b............
      ..l...l.....B.....l...l..
      .LlL.LlL....b....LlL.LlL.
      .LlL.LlL...LlL...LlL.LlL.
      ..c...c....LlL....c...c..
      ..B...B.....c.....B...B..
      ..bB..bB....B....Bb..Bb..
      ...bBBBbBB..B..BBbBBBb...
      .....bbbbBBBhBBBbbbb.....
      ..........bBBBb..........
      ...........bBb...........
      ............b............`,
  },
  {
    id: "banquet_table",
    kind: "furniture",
    foot: [2, 1],
    desc: "a round table laid for a dinner: white cloth to the floor, flowers in the middle",
    grid: `
      .............xj.jx..............
      ............jxgxgxj.............
      .........cccccgGgccccccc........
      ......ccccccccnnnccccccccccc....
      ...ccccccccccccccccccccccccccc..
      ..ccccCnnCccccccccccccCnnCccccc.
      .cccccnccncccccccccccccnccncccc.
      .ccccccccccccccccccccccccccccccc
      .cccccccccccCnnCcccccccccccccccC
      ..ccccccccccnccnccccccccccccccC.
      .CcccccccccccccccccccccccccccCC.
      .cCCCcccccccccccccccccccccCCCcC.
      .cCccCCCCCccccccccccccCCCCccCcC.
      .cCcccCccCCCCCCCCCCCCCccCcccCcC.
      .cCcccCcccCcccCccCcccCccCcccCcC.
      .cCcccCcccCcccCccCcccCccCcccCcC.
      ..CcccCcccCcccCccCcccCccCcccCC..
      ...CCcCcccCcccCccCcccCccCcCCC...
      .....CCCCcCcccCccCcccCCCCC......
      .........CCCCCCCCCCCCC..........`,
  },
  {
    id: "piano",
    kind: "furniture",
    foot: [2, 1],
    desc: "an upright piano, music on its stand",
    grid: `
      .kkkkkkkkkkkkkkkkkkkkkkkkkkkkkk.
      .kwwwwwwwwwwwwwwwwwwwwwwwwwwwwW.
      .WWWWWWWWWWWWWWWWWWWWWWWWWWWWWW.
      .kwwwwwwwwwwcccccccwwwwwwwwwwwW.
      .kwWWWWWWwwwcOOcOOcwwWWWWWWWwwW.
      .kwWwwwwkwwwcccccccwwWwwwwwkwwW.
      .kwWwwwwkwwwcOOcOOcwwWwwwwwkwwW.
      .kwWkkkkkwwwcccccccwwWkkkkkkwwW.
      .kkkkkkkkkkkkkkkkkkkkkkkkkkkkkk.
      kkcOcOccOcOcOccOcOccOcOcOccOcOkk
      kwcOcOccOcOcOccOcOccOcOcOccOcOwW
      kwcccccccccccccccccccccccccccccW
      WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW
      .wW.wwwwwwwwwwwwwwwwwwwwwwww.wW.
      .wW.wWWWWWWWWWWWWWWWWWWWWWWw.wW.
      .wW.wWwwwwwwwwwwwwwwwwwwwwkw.wW.
      .wW.wWwwwwwwwwwwwwwwwwwwwwkw.wW.
      .wW.wWkkkkkkkkkkkkkkkkkkkkkw.wW.
      .wW.wwwwwwwwwwwbbbwwwwwwwwww.wW.
      .WW.WWWWWWWWWWWWBWWWWWWWWWWW.WW.`,
  },
  // ---- the university and the tech campus
  {
    id: "globe",
    kind: "furniture",
    foot: [1, 1],
    desc: "a floor globe in a wooden cradle",
    grid: `
      ......bb......
      ....NNnnnn....
      ...NnnggnnM...
      ..NnngggggnM..
      ..nngggggnnM..
      .bnnnggggnnMb.
      kbnnnngnnnnMbW
      kwnnnnnggnnMwW
      kwwnnngggnMwwW
      .kwwnnggnMwwW.
      ..kwwMMMMwwW..
      ...kwwwwwwW...
      .....kwW......
      .....kwW......
      ....kwwwW.....
      ...kwW.kwW....
      ..kW.....kW...`,
  },
  {
    id: "server_rack",
    kind: "furniture",
    foot: [1, 1],
    lit: "xlj",
    glow: "always",
    desc: "a server rack: shelves of boxes, their lights blinking",
    grid: `
      IIIIIIIIIIIIII
      IiiiiiiiiiiiiI
      IioooooooooooI
      IioIIIIIIIIIoI
      IiojxjIIIiiIoI
      IioiiiiiiiiioI
      IioIIIIIIIIIoI
      IiojjlIIIiiIoI
      IioiiiiiiiiioI
      IioIIIIIIIIIoI
      IiojjjIIIiiIoI
      IioiiiiiiiiioI
      IioooooooooooI
      IioIIIIIIIIIoI
      IiolxjIIIiiIoI
      IioiiiiiiiiioI
      IioIIIIIIIIIoI
      IiojjjIIIiiIoI
      IioiiiiiiiiioI
      IioooooooooooI
      IiiiiiiiiiiiiI
      .ii........ii.`,
  },
  {
    id: "beanbag",
    kind: "seat",
    foot: [1, 1],
    sit: 6,
    front: 8,
    desc: "a slumped beanbag",
    grid: `
      .....vvvvv.....
      ...vvuuuuuuU...
      ..vuuuuuuuuuU..
      ..vuuuuUuuuuU..
      .vuuuUUUUuuuuU.
      .vuuUUUUUUuuuU.
      vuuuuuuuuuuuuUU
      vuuuuuuuuuuuuUU
      vuuuUuuuuuuUuUU
      uuuuuUUUUUUuuUU
      .UuuuuuuuuuUUU.
      ...UUUUUUUUU...`,
  },
  {
    id: "table_tennis",
    kind: "furniture",
    foot: [2, 1],
    desc: "a table tennis table, the net across it and a bat left on it",
    grid: `
      ..............cCCc..............
      .ccccccccccccccCCcccccccccccccc.
      .caaaaaaaaaaaaaCCaaaaaaaaaaaaac.
      .caaaaaaaaaaaaaCCaaaaxxaaaaaaac.
      .caaaaaaaaaaaaaCCaaaxxxxaaaaaac.
      .cccccccccccccccCcccxxxxccccccc.
      .caaaaaaaaaaaaaCCaaaaxxaaaaaaac.
      .caaaaacaaaaaaaCCaaaawwaaaaaaac.
      .caaaaaaaaaaaaaCCaaaaaaaaaaaaac.
      .ccccccccccccccCCcccccccccccccc.
      .AAAAAAAAAAAAAACCAAAAAAAAAAAAAA.
      ..ii.........i.CC.i.........ii..
      ..i..........i....i..........i..
      ..i..........i....i..........i..
      ..i..........i....i..........i..
      .ii.........ii....ii.........ii.`,
  },
  // ---- the back room
  {
    id: "barrel",
    kind: "furniture",
    foot: [1, 1],
    desc: "a beer barrel with its tap",
    grid: `
      ...kkkkkkkk...
      .kkwwwwwwwwkk.
      .WkkkkkkkkkkW.
      .iIIIIIIIIIIi.
      kwwWwwwWwwwWwW
      kwwWwwwWwwwWwW
      kwwWwwwWwwwWwW
      iIIIIIIIIIIIIi
      kwwWwwwWwwwWwW
      kwwWwBbWwwwWwW
      kwwWwbBBwwwWwW
      kwwWwwbWwwwWwW
      iIIIIIIIIIIIIi
      kwwWwwwWwwwWwW
      .kwWwwwWwwwWW.
      .iIIIIIIIIIIi.
      ..WWWWWWWWWW..`,
  },
  {
    id: "dartboard",
    kind: "wall",
    desc: "a dartboard in its ring, two darts in it",
    grid: `
      .....oooooo.....
      ...ooxxccxxoo...
      ..oxxOccccOxxo..
      .oxOOOccccOOOxo.
      .ocOOOOccOOOOco.
      occcOxxxxxxOccco
      ocOOxOccccOxOOco
      oxOOxccxxccxOOxo
      oxOOxccxxccxOOBh
      ocOOxOccccOxObco
      occcOxxxxxxObcco
      .ocOOOOccOOBOco.
      .oxOOOccccOOOxo.
      ..oxxOccccOxxo..
      ...ooxxccxxoo...
      .....oooooo.....`,
  },
  {
    id: "cards",
    kind: "top",
    rest: 4,
    desc: "a hand of cards and a stack of chips",
    grid: `
      ..cc.cc...
      .cxc.cOc..
      ..cCcCc.xx
      ........FF`,
  },
  // ---- the executive residence
  {
    id: "fireplace",
    kind: "wall",
    lit: "Llx",
    desc: "a stone fireplace, a clock on its mantel, the fire lit",
    grid: `
      ................bb................
      ..............bbBBbb..............
      .......Bb.....bBccBb.....Bb.......
      .......bB....bBcOccBb....bB.......
      ......bBBb...bBccOcBb...bBBb......
      tttttttttttttttttttttttttttttttttt
      ssssssssssssssssssssssssssssssssss
      SSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSS
      ..tssssssssssssssssssssssssssssS..
      ..tsSttttttttttttttttttttttttSsS..
      ..tsStssssssssssssssssssssssTSsS..
      ..tsStTTTTTTTTTTTTTTTTTTTTTsTSsS..
      ..tsStTooooooooooooooooooToSTSsS..
      ..tsStToooooooooooooooooooToTSsS..
      ..tsStToooooooooLoooooooooToTSsS..
      ..tsStToooooooLoLLooLoooooToTSsS..
      ..tsStTooooLooLLlLoLLoooooToTSsS..
      ..tsStToooLLoLLllLLLlLooooToTSsS..
      ..tsStToooLlLLlllLLllLoLooToTSsS..
      ..tsStTooxLllxllllxllLxLooToTSsS..
      ..tsStToWwwwwWWwwwwwWWwwwWToTSsS..
      ..tsStToiWWWWiiWWWWWiiWWWiToTSsS..
      ..tsStToiooiooiooiooiooiooToTSsS..
      TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT`,
  },
];
