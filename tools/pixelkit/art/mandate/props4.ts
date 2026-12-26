// Round 10 props: the town's dressing (the art around the buildings). Kinds of
// tree, bushes and flowers for its green; hay, sheep and cows for its fields;
// post boxes, bins, bicycles, phone boxes, shelters, café tables, notice
// boards, parked cars and vans for its streets; swings and a slide for its
// parks; washing on the line behind its homes; parasols, huts and boats for its
// beaches; ducks and buoys for its water; and the squares' centrepieces.
//
// They are cosmetic: the layout places them last (web/src/hub/layoutV2/
// scatter.ts), and works, faults and pitches take their ground from them. Drawn
// as text grids like rounds 1 and 4, with the automatic outline and the lints.
// No text on any of them (R14): a poster is coloured paper, a stop is a disc.
//
// Extra legend (on top of props.ts and props2.ts):
//   1 blossom    3 4 plum base, light    5 6 sky blue base, light    7 8 teal base, shade    9 teal light
import type { PropDef2 } from "./props2";

export const PROP4_LEGEND_RAMPS: Readonly<Record<string, readonly [string, number]>> = {
  1: ["blush", 0],
  3: ["cloth_plum", 0],
  4: ["cloth_plum", 1],
  5: ["cloth_sky", 0],
  6: ["cloth_sky", 1],
  7: ["cloth_teal", 0],
  8: ["cloth_teal", -1],
  9: ["cloth_teal", 1],
};

/** A prop definition as props.ts reads it (lit parts as round 1's lamp has, with a bollard's small pool). */
export interface PropDef4 extends PropDef2 {
  lit?: string;
  pool?: "bollard";
}

/** The same drawing in other colours: each pair of characters swaps one for another. */
const recolour = (d: PropDef4, swaps: Readonly<Record<string, string>>): PropDef4 => ({ ...d, grid: [...d.grid].map((ch) => swaps[ch] ?? ch).join("") });
/** The same drawing facing the other way. */
const mirror = (d: PropDef4): PropDef4 => {
  const rows = d.grid.split("\n").map((r) => r.trim()).filter(Boolean);
  const w = Math.max(...rows.map((r) => r.length));
  return { ...d, grid: rows.map((r) => [...r.padEnd(w, ".")].reverse().join("")).join("\n"), ...(d.left !== undefined ? { left: w - 16 - d.left } : {}) };
};

// ---------------------------------------------------------------------------
// Green

/** An old oak: a wide crown in clumps over a stout trunk. */
const OAK: PropDef4 = {
  grid: `
    ............nnnnnnn.............
    .........nnnmmmmnnnnn...........
    .......nnmmmmmmnnnnnnnnn........
    ......nmmmmmnnnnnnmmnnnnN.......
    .....nmmmnnnnnnnmmmmmnnnNNN.....
    ...nnnmnnnnnnnnmmmmnnnnnNNNNN...
    ..nmmmnnnnNNnnnnmnnnnnnNNNNNNN..
    .nmmmmnnnNNNNnnnnnnnnnNNNnnnNNN.
    .nmmnnnnnNNNnnnnnnnNNNNNnmnnnNN.
    nmmnnnnnNNNnnnmmnnnNNNNnnmnnnNNN
    nmnnnnnNNNnnmmmmnnnNNNNnnnnnNNNN
    nnnnnnNNNNnnmmnnnnnnNNNNnnnNNNNN
    nnnnnNNNNNnnnnnnnnnNNNNNNNNNNNMN
    .nnnNNnnNNNnnnnnnnNNNNNNNNNNNMN.
    .NNNNnmnnNNNnnnnNNNNNNnnNNNNMMN.
    ..NNNnnnnNNNNNNNNNNNNNnNNNNMMN..
    ...MNNNNNNNNNNNNNNNNNNNNNMMMM...
    ....MMNNNNMMNNNNNNNMMNNNMMM.....
    ......MMMMM.wwwWWMMMMMMMM.......
    ............wwwWWW..............
    ............kwwWWW..............
    ............kwwwWW..............
    ...........kwwwwWWW.............
    ..........wwwWwwWWWW............`,
  base: 23,
  shadow: { box: [0, 0, 16, 13], height: 30 },
};

/** A birch: a slim crown of light leaves on a white trunk. */
const BIRCH: PropDef4 = {
  grid: `
    ......mmm.......
    ....mmFFmm......
    ...mFFmmmmn.....
    ...mFmmmmmnn....
    ..mFFmmnmmnn....
    ..mmmmnnmmmnn...
    .mFFmmmmmnnnn...
    .mFmmmmmnnmnn...
    .mmmnnmmmmmnnn..
    ..mmmmmmnnnnnn..
    ..mFmmmnnnnnN...
    ..mmmnnnmnnnN...
    ...mmmmnnnnN....
    ....nmnnnNN.....
    ......nNN.......
    ......cC........
    ......OC........
    ......cC........
    ......cO........
    ......cC........
    .....ccCC.......`,
  base: 20,
  shadow: { box: [4, 3, 12, 13], height: 26 },
};

/** A cherry in blossom. */
const BLOSSOM: PropDef4 = {
  grid: `
    ........1111............
    ......11cc11111.........
    ....111cc1111c1444......
    ...1cc1111111cc11444....
    ..11c1111441111114444...
    ..1111cc14441111111444..
    .11111c111411cc1114444..
    .11441111111c1111444444.
    .1444411cc11111114443444
    .444411111111144444334..
    ..44411441114444444344..
    ...444444411444443344...
    ....344444.w444433......
    ......333..wW33.........
    ...........wW...........
    ...........wWW..........
    ..........wwWW..........`,
  base: 16,
  shadow: { box: [2, 4, 14, 13], height: 22 },
};

const TALL_PINE: PropDef4 = {
  grid: `
    .......m........
    .......nN.......
    ......mnN.......
    ......mnNN......
    .....mnnNN......
    ......nnN.......
    .....mnnNN......
    ....mnnnNNN.....
    ....mnnNNNN.....
    .....mnnNN......
    ....mnnnNNN.....
    ...mmnnnNNNN....
    ...mnnnNNNNM....
    ....mnnnNNN.....
    ...mnnnnNNNN....
    ..mmnnnNNNNNM...
    ..MnnnnNNNNMM...
    ...MMMNNNMMM....
    .......wW.......
    .......wW.......
    ......wwWW......`,
  base: 20,
  shadow: { box: [4, 4, 12, 13], height: 30 },
};

const BUSH: PropDef4 = {
  grid: `
    .....nnnn.......
    ...nnmmmnnn.....
    ..nmmmnnnnnnNN..
    .nmmnnnnmmnnNNN.
    .nmnnnnmmnnNNNN.
    .nnnnnnnnnNNNNM.
    ..NNNnnNNNNNMM..
    ...MMMMMMMMMM...`,
  base: 12,
};
const BUSH_LOW: PropDef4 = {
  grid: `
    ...nnn....nn....
    ..nmmnnnnnmnN...
    .nmmnnnnmmnnNN..
    .nnnnnnnnnnNNN..
    ..NNNNnNNNNMM...
    ....MMMMMMM.....`,
  base: 11,
};

const FLOWERS: PropDef4 = {
  grid: `
    ..Y...Y.....
    .YlY.YlY.Y..
    ..n.Y.n.YlY.
    .nnYlYnn.n..
    ..nnYnnnnnN.
    ...NNnNNNN..`,
  base: 10,
};

const ROCK: PropDef4 = {
  grid: `
    ....tttt......
    ..tttssssS....
    .ttsssssssSS..
    .tssssSsssSSS.
    .sssssSSssSSS.
    ..SSSSSSSSSS..`,
  base: 11,
};
const ROCK_SMALL: PropDef4 = {
  grid: `
    ...ttt....
    .tttssS...
    .tssssSS..
    .sSSSSSStt
    ..SSSS.sSS`,
  base: 10,
};

// ---------------------------------------------------------------------------
// Fields

const BALE: PropDef4 = {
  grid: `
    ....FFFFFFF....
    ..FFFffffffff..
    .FFffllllffffl.
    .FfflffffllfflL
    FfflffllffLffLL
    FfflflffLfLffLL
    FfflflLLffLffLL
    .FfflffffLffLLL
    .fffflLLLfffLL.
    ..lffffffffLL..
    ....LLLLLLL....`,
  base: 12,
};
const BALE_STACK: PropDef4 = {
  grid: `
    .....FFFFFFFFFF.....
    .....fFffFfffFfL....
    .....flffflffflL....
    .....LLLLLLLLLLL....
    FFFFFFFFFFFFFFFFFFF.
    fFfffFffLfFfffFfffLL
    flffflfffLflffflffLL
    fffflfffLLfffflfffLL
    LLLLLLLLLLLLLLLLLLL.`,
  base: 11,
};

const SCARECROW: PropDef4 = {
  grid: `
    ......lllll.....
    .....lLLLLLl....
    ...llllllllllL..
    .....fFFFFf.....
    .....fOFFOf.....
    .....fFFFFf.....
    ......hhhH......
    f.jjjjhhhjjjJ.f.
    ffjjjjjJjjjjJJff
    f.....jJjj.....f
    ......jjjJ......
    ......jJjJ......
    ......jjjJ......
    ......f.wf......
    ........w.......
    ........w.......
    ........w.......
    .......nwn......`,
  base: 14,
};

const SHEEP: PropDef4 = {
  grid: `
    ......ccc.ccc...
    .OO.cccccccccccc
    OOOOcccCccccCccc
    OYOOccccccCccccc
    OOOcccCccccccCcC
    .OO.ccccCccccCC.
    .....CCCCCCCCC..
    .....OO.....OO..
    .....O......O...`,
  base: 11,
};
const SHEEP_GRAZING: PropDef4 = {
  grid: `
    .......ccc.ccc..
    .....ccccccccccc
    ....cccCccccCccc
    ....ccccccCccccC
    .OOOccCccccccCCC
    OOOO.CCCCCCCCCC.
    OYOO..OO.....OO.
    .OO...O......O..`,
  base: 11,
};

const COW: PropDef4 = {
  grid: `
    .C...C..............
    ..OOO.cccccOOOOcccc.
    .OcOOcccccOOOOOOcccO
    OOcOOOcccccOOOOccccO
    cccOOOOccccccccccOcO
    c1cOOOOOcccccccOOO.O
    .cc.OOOccccccccOOO.O
    .....cccccccc11cOO..
    .....cC.cC..cC.cC...
    .....cC.cC..cC.cC...
    .....OO.OO..OO.OO...`,
  base: 12,
};

// ---------------------------------------------------------------------------
// Streets

const POST_BOX: PropDef4 = {
  grid: `
    ..hhhhh..
    .rhhhhhH.
    .hHHHHHH.
    .rhhhhhH.
    .rOOOOhH.
    .rhhhhhH.
    .rhccchH.
    .rhccchH.
    .rhhhhhH.
    .rhhhhhH.
    .rhhhhhH.
    .rhhhhhH.
    .OOOOOOO.
    .OOOOOOO.`,
  base: 13,
};

const BIN: PropDef4 = {
  grid: `
    ..IIIII..
    .UUUUUUU.
    .uuuuuuU.
    ..uUuUU..
    ..uUuUU..
    ..uUuUU..
    ..uUuUU..
    ..uuuUU..
    ..iiiii..`,
  base: 12,
};

/** A bicycle against its stand (its spokes the colour of the paving it stands on). */
const BICYCLES: PropDef4 = {
  grid: `
    .....OO.......OO....
    ......i........OO...
    .....hhhhhhhhhhi....
    ......h......h.i....
    ..iiiihh....hiiii...
    .ipppih.h..hippphi..
    ippppphi.hh.ipppphi.
    ipphhhhhhh..ippppii.
    ippppp.i....ippppp..
    .ipppi.......ipppi..
    ..iii.........iii...`,
  base: 12,
};

/** A phone box: lit at night. */
const PHONE_BOX: PropDef4 = {
  grid: `
    ..rrrrrrrH..
    .rhhhhhhhHH.
    .hccccccccH.
    .rhhhhhhhHH.
    .rhgyhygGHH.
    .rhgghggGHH.
    .rhhhhhhhHH.
    .rhyghggGHH.
    .rhgghggGHH.
    .rhhhhhhhHH.
    .rhgyhygGHH.
    .rhgghggGHH.
    .rhhhhhhhHH.
    .rhyghggGHH.
    .rhgghggGHH.
    .rhhhhhhhHH.
    .rhhhhhhhHH.
    .rhhhhhhhHH.
    .HHHHHHHHHH.`,
  base: 14,
  lit: "gyG",
  pool: "bollard",
};

/** A bus shelter: a roof on posts, glass behind a bench, the stop's disc on its pole. */
const SHELTER: PropDef4 = {
  grid: `
    jjjjjjjjjjjjjjjjjjjjjjjj..hhhh.
    jJJJJJJJJJJJJJJJJJJJJJJJ.hhcchH
    .IIIIIIIIIIIIIIIIIIIIII..hccccH
    .I.gggggggggggggggggg.i..hhcchH
    .I.gyygggggygggggGggg.i...hhhH.
    .I.gyggggyyggggggGGgg.i....iI..
    .I.ggggggygggggggGggg.i....i...
    .I.gggggggggggggggggg.i....i...
    .I.gggggggggggggggggg.i....i...
    .I.IIIIIIIIIIIIIIIIII.i....i...
    .Ikkkkkkkkkkkkkkkkkkkki....i...
    .IwwwwwwwwwwwwwwwwwwwWi....i...
    .I..i..............i..i....i...
    .I..i..............i..i....i...
    .I....................i....i...
    .I....................i...iii..`,
  base: 13,
  left: 0,
};

/** A café table under a parasol, a chair either side. */
const CAFE: PropDef4 = {
  grid: `
    .........I..........
    ......hhcchhcc......
    ....hhhcccchhccCC...
    ...hhhhcccchhhccCC..
    ..HHHHCCCCCHHHCCCCC.
    .........I..........
    .........I..........
    .i.......I.......i..
    .i......cIc......i..
    .i...kkkkkkkkk...i..
    .iii.WWWWWWWWW.iii..
    .i.i.....I.....i.i..
    .i.i.....I.....i.i..
    ........iii.........`,
  base: 13,
};

const NOTICE_BOARD: PropDef4 = {
  grid: `
    .kkkkkkkkkkkkkkkkk.
    kwwwwwwwwwwwwwwwwwW
    .wccccuuuucccYYYYW.
    .wcCCcuuuucCcYYYYW.
    .wccccuuuucccYllYW.
    .wcCCcuuuuuuuYYYYW.
    .wcccc5555uuucccuW.
    .wuuuu5665uuucCcuW.
    .wuuuu5555uuucccuW.
    .WWWWWWWWWWWWWWWWW.
    ..w.............W..
    ..w.............W..
    ..w.............W..
    ..w.............W..`,
  base: 13,
};

const CRATES: PropDef4 = {
  grid: `
    ....kkkkkkkk........
    ....kwWwwWwW........
    ....kwWwwWwW........
    ....kWWWWWWW........
    ....kwWwwWwW........
    kkkkkkkkkkkkkkkkk...
    kwWwwWwWkwWwwwWwW...
    kwWwwWwWkwWwwwWwWcC.
    kWWWWWWWkWWWWWWWWccC
    kwWwwWwWkwWwwwWwWcCC
    WWWWWWWWWWWWWWWWWCC.`,
  base: 12,
};
const BARRELS: PropDef4 = {
  grid: `
    ....kkkkk.......
    ...kwwwwwW......
    ...iiiiiii......
    ...kwwwwwW......
    ...kwwwwwW......
    .kkkkkkkkkkkkk..
    kwwwwwWkwwwwwW..
    iiiiiiiiiiiiii..
    kwwwwwWkwwwwwW..
    kwwwwwWkwwwwwW..
    iiiiiiiiiiiiii..
    .WWWWW..WWWWW...`,
  base: 12,
};

/** A parked car, side on (two cells long). */
const CAR: PropDef4 = {
  grid: `
    ........hhhhhhhhhh..........
    .......rgggghggggghH........
    ......rgyyggHgyyggghH.......
    .....rgyggggHgygggggHH......
    .rrrrrrrrrrrHrrrrrrrrrhhhhh.
    rhhhhhhhhhhhHhhhhhhhhhhhhhHH
    YhhhhhhhhIhhHhhhIhhhhhhhhhHr
    hhhhhhhhhhhhHhhhhhhhhhhhhhHH
    IhhOOOOhhhhhHhhhhhhhOOOOhHHI
    IHOOiiOOHHHHHHHHHHHOOiiOOHHI
    ...OIIO.............OIIO....
    ....OO...............OO.....`,
  base: 12,
  left: 0,
};
/** A small van, side on. */
const VAN: PropDef4 = {
  grid: `
    .....cccccccccccccccccccccc.
    ....cccccccccccccccccccccccC
    ...cgggcCccccccccccccccccccC
    ..cgyygcCccccccccccccccccccC
    ..cgygGcCcccc777777777ccccCC
    .cggggGcCcccc777777777ccccCC
    ccccccccCcccc777777777ccccCC
    cccccccICccccccccccccccccCCC
    YccccccccCcccccccccccccccCCh
    cccccccccCccccccccccccccCCCC
    IcOOOOcccCcccccccccOOOOcCCCI
    ICOOiiOOCCCCCCCCCCOOiiOOCCCI
    ...OIIO............OIIO.....
    ....OO..............OO......`,
  base: 12,
  left: 0,
};
/** A parked car seen from behind (streets that run north and south). */
const CAR_END: PropDef4 = {
  grid: `
    ...rhhhhhhh...
    ..rhhhhhhhhH..
    ..hggggggggH..
    .rgyyggggggGH.
    .hgyggggggGGH.
    .hhhhhhhhhhHH.
    rrrrrrrrrrrrrH
    rhhhhhhhhhhhhH
    aahhhhhhhhhhaA
    aahhhccccchhaA
    hhhhhhhhhhhhhH
    IIIIIIIIIIIIII
    HOOOHHHHHHOOOH
    .OOO......OOO.`,
  base: 13,
};

// ---------------------------------------------------------------------------
// Parks and yards

const SWINGS: PropDef4 = {
  grid: `
    ..hhhhhhhhhhhhhhhhhhhhhhhh..
    ..hH..I..I......I..I....hH..
    ..hH..I..I......I..I....hH..
    .hH...I..I......I..I....hH..
    .hH...I..I.....I..I......hH.
    .hH...I..I.....I..I......hH.
    .hH...I..I.....I..I......hH.
    .hH...I..I....I..I.......hH.
    hH....I..I....I..I........hH
    hH....I..I....I..I........hH
    hH...OOOOOO..OOOOOO.......hH
    hH........................hH
    hH........................hH`,
  base: 13,
  left: 0,
};
const SLIDE: PropDef4 = {
  grid: `
    ....I..I..............
    ....IIII..............
    ...IbbbbY.............
    ...I.ii.YYY...........
    ..IIII.YYlYY..........
    ..I..I..YYlYY.........
    .IIIII....YYlYY.......
    .I...I......YYlYY.....
    IIIIII........YYlYYYY.
    I....I..........llllY.`,
  base: 12,
};
const FLOWER_BED: PropDef4 = {
  grid: `
    ...h..Y..1..h...
    .hrnhYlYn1cnhr..
    .nhnnnYnnn1nnhn.
    nnnYnnhnncnYnnnN
    nnYlYhrhncccYlnN
    tnnYnnhnnncnYnNS
    tttttttttttttttS
    .SSSSSSSSSSSSSS.`,
  base: 12,
};

/** Washing on the line, behind the homes. */
const WASHING: PropDef4 = {
  grid: `
    w............................W
    wCCCCCCCCCCCCCCCCCCCCCCCCCCCCW
    w..cccccc..hhhhhh..5555..jjj.W
    w..cccccc.hhhhhhhh.5665..jJj.W
    w..ccccCc...hhhH...5555..jJj.W
    w..cccccc...hhhH...5665..jJj.W
    w..cCcccc...hhhH...5555..j.j.W
    w..cccccc...hhhH.........j.j.W
    w..cccccC................j.j.W
    w............................W
    w............................W
    w............................W
    w............................W`,
  base: 12,
  left: 0,
};

const CAT: PropDef4 = {
  grid: `
    ..............a.
    .a.a..........a.
    .aaa.........aa.
    aOaOa.aaaaaaaa..
    aaaaaaaAaaAaaa..
    .cccaaaaAaaAaA..
    ..ccAAAAAAAAA...`,
  base: 11,
};
const PIGEONS: PropDef4 = {
  grid: `
    ..d.................
    .a7d................
    ..dddd..........d...
    ..dddzz........d7a..
    ...a.a......zdddd...
    ...........zzddd....
    .............a.a....
    ....................
    .......d............
    ......a7d...........
    .......dddd.........
    .......dddzz........
    ........a.a.........`,
  base: 13,
};

// ---------------------------------------------------------------------------
// Beaches and water

/** A parasol over a towel. */
const PARASOL: PropDef4 = {
  grid: `
    ........I...........
    ......hhcchh........
    ....hhhcccchhcc.....
    ...hhhhcccchhhccc...
    ..hhhhhcccchhhhccc..
    ..H.HH.CCCC.HHH.CC..
    ........I...........
    ........I...........
    ........I.6666666666
    ........I6555555556.
    .......CI5666666665.
    ......CCC5555555556.`,
  base: 12,
};

/** A beach hut in painted stripes. */
const HUT: PropDef4 = {
  grid: `
    .......cc.......
    .....cc55cc.....
    ...cc555555cc...
    .cc5555cc5555cc.
    cc555555555555cc
    ..5c5c5c5c5c5C..
    ..5c5c5c5c5c5C..
    ..5ckkkkkkkc5C..
    ..5ckwwwwwWc5C..
    ..5ckwwwwwWc5C..
    ..5ckwwwwwWc5C..
    ..5ckwwwIwWc5C..
    ..5ckwwwwwWc5C..
    ..5ckwwwwwWc5C..
    ..5ckwwwwwWc5C..
    ..WWWWWWWWWWWW..`,
  base: 13,
};

/** A rowing boat pulled up on the sand. */
const ROWBOAT: PropDef4 = {
  grid: `
    kk..................kk
    7kkkkkkkkkkkkkkkkkkkk8
    777WWWWkkWWWWWkkWWW788
    .7777777777777777778..
    ..cccccccccccccccccC..
    ...88888888888888888..`,
  base: 11,
  left: 3,
};

/** A fishing boat with a cabin. */
const TRAWLER: PropDef4 = {
  grid: `
    ..........i.............
    ..........i.............
    ..........iaaa..........
    ....i.....iaaa..........
    ....i....cccccccc.......
    ....i....cggcggcC.......
    ....i....cygcygcC.......
    ....iIIIIccccccCC.......
    ....i....ccccccCC....cc.
    hhh.kkkkkkkkkkkkkkkkkhh.
    hhhhhhhhhhhhhhhhhhhhhhH.
    .cccccccccccccccccccccC.
    .HHHHHHHHHHHHHHHHHHHHH..
    ..OOOOOOOOOOOOOOOOOOO...`,
  base: 13,
};
/** A yacht under sail. */
const YACHT: PropDef4 = {
  grid: `
    .........w..........
    ........cw..........
    ........cwc.........
    .......ccwcc........
    .......ccwccC.......
    ......cccwcccC......
    ......cccwcccC......
    .....ccccwccccC.....
    .....ccccwccccC.....
    ....cccccwcccccC....
    ....hhhhhwhhhhhH....
    ...ccccccwccccccC...
    ...CCCCCCwCCCCCCC...
    .........w..........
    .kkkkkkkkkkkkkkkkkk.
    .jjjjjjjjjjjjjjjjjJ.
    ..cccccccccccccccC..
    ...JJJJJJJJJJJJJJ...`,
  base: 13,
};
const BUOY: PropDef4 = {
  grid: `
    ...Y...
    ...i...
    ..iii..
    ..i.i..
    .hhhhH.
    .ccccC.
    hhhhhHH
    hhhhhHH
    .VVVVV.`,
  base: 12,
};
const DUCKS: PropDef4 = {
  grid: `
    ..uu.............
    .auOu............
    ..cc..w..........
    ..kwwwww....ff...
    ...kwwW....af....
    ..VVVVVV....ffff.
    ............VVVV.
    .....ff..........
    ....af...........
    .....ffff........
    .....VVVV........`,
  base: 12,
};

// ---------------------------------------------------------------------------
// The squares' centrepieces (each stands on two cells by two, as round 1's fountain did)

/** A round fountain of two bowls. */
const FOUNTAIN: PropDef4 = {
  grid: `
    ................V...............
    ..............V.v.V.............
    .............V.VvV.V............
    ............V...v...V...........
    ............ttttttttt...........
    ...........tVvvvvvvvVS..........
    ............SssssssSS...........
    .............V.tsS.V............
    ............v..tsS..v...........
    ............V..tsS..V...........
    .........ttttttttttttttt........
    ........tVvvvvvvvvvvvvvVS.......
    .........SssssssssssssSS........
    ........V..SSttsssSSS..V........
    .....ttttttttttsssSttttttttt....
    ...ttvvvVvvvvvtsssSvvvvvVVvvtt..
    ..tvvvvvvvvVvvtsssSvvvvvvvvvvvt.
    .tvvVVvvvvvvvvvvvvvvvvvVvvvvvvvt
    .tvvvvvvvvvvvvVVVvvvvvvvvvvVvvvt
    .ttvvvvvVVvvvvvvvvvvvvvvvvvvvvtS
    .tttvvvvvvvvvvvvvvvVVvvvvvvvttsS
    .tstttvvvvvvvvvvvvvvvvvvvtttssSS
    ..tssstttttttttttttttttttsssSSS.
    ...tsssssssssssssssssssssssSSS..
    .....SSSSSSSSSSSSSSSSSSSSSSS....`,
  base: 8,
  left: 0,
  shadow: { box: [2, 13, 30, 31], height: 10 },
};

/** A figure on a plinth, an arm raised to the town, railings round its foot. */
const STATUE: PropDef4 = {
  grid: `
    ...................99...........
    ...................97...........
    ...............99..97...........
    ..............9777.97...........
    ..............9778977...........
    ..............9777978...........
    ...............77878............
    .............9977778............
    ............997777788...........
    ............97777778............
    ............97.7777878..........
    ............97.777778...........
    ............77.977778...........
    ............78.977878...........
    ...............977878...........
    ..............9777888...........
    ..............9777788...........
    ..............9777788...........
    ...........tttttttttttt.........
    ............sssssssssS..........
    ............tsssssssSS..........
    ............tsYYYYYsSS..........
    ............tsYYYYYsSS..........
    ............tsssssssSS..........
    ............tsssssssSS..........
    ............tsssssssSS..........
    ..........tttttttttttttt........
    ..........ssssssssssssSS........
    ........tttttttttttttttttt......
    .i..i..isssssssssssssssssSi..i..
    .I..I..ISSSSSSSSSSSSSSSSSSI..I..
    .iiiiiiiiiiiiiiiiiiiiiiiiiiiii..
    .i..i..i..i..i..i..i..i..i..i...
    .i..i..i..i..i..i..i..i..i..i...`,
  base: 15,
  left: 0,
  shadow: { box: [8, 14, 24, 28], height: 26 },
};

/** The old tree of the square, a bench round its trunk. */
const SQUARE_TREE: PropDef4 = {
  grid: `
    ...............nnnnnn...................
    ...........nnnnmmmmnnnnnn...............
    ........nnnmmmmmmmnnnnnnnnnnn...........
    ......nnmmmmmmnnnnnnnmmmnnnnnNN.........
    ....nnmmmmmnnnnnnnnmmmmmmnnnnNNNN.......
    ...nmmmmnnnnnnNnnnmmmmmnnnnnnNNNNNN.....
    ..nmmmnnnnnnNNNNnnnmmmnnnnnnNNNnnnNNN...
    .nmmmnnnmmnNNNNNNnnnnnnnnnnNNNnmmnnNNN..
    .nmmnnnmmmmnNNNNnnnnnnnnnNNNNnnmmnnnNNN.
    nmmnnnnmmmnnnNNnnnnnmmnnnNNNNnnnnnnNNNNN
    nmnnnnnnnnnnnnnnnnmmmmmnnnNNNNnnnnNNNNNN
    nnnnnnnnnnNNnnnnnmmmmnnnnnNNNNNNNNNNNNMN
    nnnnnnnNNNNNNNnnnnnnnnnnnNNNNNNNNNNNNMMN
    .nnNNNNNnnnNNNNnnnnnnnnNNNNNnnnNNNNNMMN.
    .NNNNNNnmmnnNNNNNnnNNNNNNNNnmnnnNNNMMMN.
    ..NNNNNnnnnnNNNNNNNNNNNNNNNnnnnNNNMMMM..
    ...MNNNNnnNNNNNNNNNNNNNNNNNNNNNNNMMMM...
    ....MMNNNNNNMMMNNNNNNNNNMMNNNNMMMMM.....
    ......MMMMMMMM..wwwWWMMMMMMMMMMM........
    ..........MMM...kwwWWW...MMM............
    ................kwwWWW..................
    ................kwwwWW..................
    ................kwwwWW..................
    ...............kwwwwWWW.................
    ........kkkkkkkkkkkkkkkkkkkkkkk.........
    ......kkwwwwwwwwwwwwwwwwwwwwwwwkk.......
    ......wwWWWWWWWWWWWWWWWWWWWWWWWWW.......
    ......WW.i.....i........i.....iWW.......
    .........i.....i........i.....i.........
    .........i.....i........i.....i.........`,
  base: 12,
  left: 4,
  shadow: { box: [-2, -2, 34, 26], height: 30 },
};

/** A clock on an iron post over a ring of flowers. */
const SQUARE_CLOCK: PropDef4 = {
  grid: `
    ...............ii...............
    ..............iIIi..............
    .............iiiiii.............
    ...........iiiiiiiiii...........
    ...........icccccccci...........
    ...........iccccOccci...........
    ...........iccccOccci...........
    ...........icccOOccci...........
    ...........icccccccci...........
    ...........icccccccci...........
    ...........iiiiiiiiii...........
    .............iIIIIi.............
    ...............Ii...............
    ...............Ii...............
    ..............iIii..............
    ...............Ii...............
    ...............Ii...............
    ...............Ii...............
    ...............Ii...............
    ...............Ii...............
    ...............Ii...............
    ......h...Y....Ii...Y...h.......
    ....hrhn1YlYnhnIinhYlYn1hrn.....
    ...nnhnn1cYnnrhIihnnY1cnnhnnN...
    ..nYnnhnn1nnYnnnnnYnnn1nhnnYnN..
    ..YlYhrhnnnYlYnhnYlYnnnhrhYlYN..
    ..tYnnhnnnnnYnhrhnYnnnnnhnnYnS..
    ..ttttttttttttttttttttttttttSS..
    ...sssssssssssssssssssssssSSS...
    .....SSSSSSSSSSSSSSSSSSSSSS.....`,
  base: 13,
  left: 0,
  shadow: { box: [3, 18, 29, 30], height: 6 },
};

/** The kinds round 10 adds. */
export function round10Props(): Record<string, PropDef4[]> {
  const carIn = (a: string, b: string, l: string) => recolour(CAR, { h: a, H: b, r: l });
  const endIn = (a: string, b: string, l: string) => recolour(CAR_END, { h: a, H: b, r: l });
  const cars = [CAR, carIn("j", "J", "5"), carIn("7", "8", "9"), carIn("l", "L", "Y"), carIn("c", "C", "c")];
  return {
    bush: [BUSH, BUSH_LOW, recolour(BUSH, { m: "1" }), recolour(BUSH, { m: "c" })],
    flowers: [FLOWERS, recolour(FLOWERS, { Y: "c", l: "Y" }), recolour(FLOWERS, { Y: "4", l: "1" }), recolour(FLOWERS, { Y: "h", l: "O" })],
    rock: [ROCK, ROCK_SMALL],
    hay: [BALE, BALE, BALE_STACK],
    scarecrow: [SCARECROW],
    sheep: [SHEEP, SHEEP_GRAZING, mirror(SHEEP), mirror(SHEEP_GRAZING)],
    cow: [COW, mirror(COW), recolour(COW, { O: "W" })],
    post_box: [POST_BOX],
    bin: [BIN],
    bicycles: [BICYCLES, recolour(BICYCLES, { h: "7" })],
    phone_box: [PHONE_BOX],
    shelter: [SHELTER],
    cafe: [CAFE, recolour(CAFE, { h: "7", H: "8" }), recolour(CAFE, { h: "l", H: "L" })],
    notice_board: [NOTICE_BOARD],
    crates: [CRATES, BARRELS],
    // Side on: facing left, then the same facing right; the van last of each.
    car: [...cars, VAN, ...cars.map(mirror), mirror(VAN)],
    car_end: [CAR_END, endIn("j", "J", "5"), endIn("7", "8", "9"), endIn("l", "L", "Y"), endIn("c", "C", "c")],
    swings: [SWINGS],
    slide: [SLIDE, mirror(SLIDE)],
    flower_bed: [FLOWER_BED, recolour(FLOWER_BED, { h: "3", r: "4" })],
    washing: [WASHING, mirror(WASHING), recolour(WASHING, { h: "7", H: "8", j: "l", J: "L" })],
    cat: [CAT, recolour(mirror(CAT), { a: "O", A: "O", O: "Y" }), recolour(CAT, { a: "C", A: "s" })],
    pigeons: [PIGEONS, mirror(PIGEONS)],
    parasol: [PARASOL, recolour(PARASOL, { h: "7", H: "8", 5: "a", 6: "r" }), recolour(PARASOL, { h: "l", H: "L", 5: "3", 6: "4" })],
    beach_hut: [HUT, recolour(HUT, { 5: "h" }), recolour(HUT, { 5: "7" }), recolour(HUT, { 5: "l" })],
    rowboat: [ROWBOAT, recolour(ROWBOAT, { 7: "h", 8: "H" }), recolour(ROWBOAT, { 7: "j", 8: "J" })],
    buoy: [BUOY],
    ducks: [DUCKS, mirror(DUCKS)],
    statue: [STATUE],
    square_tree: [SQUARE_TREE],
    square_clock: [SQUARE_CLOCK],
  };
}

/** Kinds of tree after round 1's two, in the shares a wood has them (a kind is picked by its place in the list). */
export function trees10(first: readonly PropDef2[]): PropDef4[] {
  const [a, b] = first as [PropDef2, PropDef2];
  return [a, b, OAK, BIRCH, a, b, BLOSSOM, OAK, a, BIRCH, b];
}
export const pines10 = (first: readonly PropDef2[]): PropDef4[] => [...first, TALL_PINE];
export const boats10 = (first: readonly PropDef2[]): PropDef4[] => [...first, TRAWLER, YACHT, mirror(TRAWLER), recolour(YACHT, { h: "7", H: "8" })];
export const fountains10 = (): PropDef4[] => [FOUNTAIN];
