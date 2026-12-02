// Native vs WASM determinism parity (DEC-041 rule 7, TEST-001).
// Usage:
//   node scripts/wasm-parity.mjs <seed> <turns> <expected-native-hash> [size]
//   node scripts/wasm-parity.mjs [--pkg <dir>] --cases <file>
// One case (size medium unless given), or a file of cases, one per line:
// `<seed> <size> <turns> <expected-native-hash>` (`#` starts a comment;
// scripts/wasm-parity.sh writes it from the native build).
// The engine is the Node build (target/wasm-node; MANDATE_WASM_NODE points at
// another, for side-by-side checkouts) unless --pkg names a web package
// (`--target web`, as scripts/build-wasm.sh writes web/src/engine/pkg): that
// is the very file the app downloads, names stripped, run here as it is.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const require = createRequire(import.meta.url);
const here = path.dirname(fileURLToPath(import.meta.url));

const args = process.argv.slice(2);
let pkg = null;
let casesFile = null;
const rest = [];
for (let i = 0; i < args.length; i++) {
  if (args[i] === "--pkg") pkg = args[++i];
  else if (args[i] === "--cases") casesFile = args[++i];
  else rest.push(args[i]);
}

async function engine() {
  if (pkg) {
    const dir = path.resolve(pkg);
    const mod = await import(pathToFileURL(path.join(dir, "mandate_wasm.js")).href);
    mod.initSync({ module: readFileSync(path.join(dir, "mandate_wasm_bg.wasm")) });
    return { WasmSession: mod.WasmSession, label: `web package ${pkg}` };
  }
  const dir = process.env.MANDATE_WASM_NODE
    ? path.resolve(process.env.MANDATE_WASM_NODE)
    : path.join(here, "../target/wasm-node");
  return { WasmSession: require(path.join(dir, "mandate_wasm.js")).WasmSession, label: `node build ${dir}` };
}

function cases() {
  if (casesFile) {
    const text = readFileSync(casesFile === "-" ? 0 : casesFile, "utf8");
    return text
      .split("\n")
      .map((l) => l.replace(/#.*/, "").trim())
      .filter((l) => l)
      .map((l) => {
        const [seed, size, turns, expected] = l.split(/\s+/);
        if (!expected) throw new Error(`bad case line: ${l}`);
        return { seed, size, turns: Number(turns), expected };
      });
  }
  const [seed = "1", turns = "50", expected, size = "medium"] = rest;
  return [{ seed, size, turns: Number(turns), expected }];
}

const { WasmSession, label } = await engine();
const list = cases();
let failed = 0;
for (const c of list) {
  const s = new WasmSession();
  let id = 0;
  const send = (body) => {
    const res = JSON.parse(s.handle(JSON.stringify({ protocol_version: 1, request_id: ++id, body })));
    if (res.result.status !== "ok") throw new Error(JSON.stringify(res.result.error));
    return res.result.body;
  };
  send({ kind: "new_game", payload: { seed: c.seed, size: c.size } });
  for (let i = 0; i < c.turns; i++) send({ kind: "command", payload: { type: "end_turn" } });
  const hash = s.stateHash();
  s.free?.();
  if (list.length > 1 || casesFile) console.log(`${c.seed} ${c.size} ${c.turns} ${hash}`);
  else console.log(hash);
  if (c.expected && c.expected !== hash) {
    console.error(`PARITY FAILURE (${label}): seed ${c.seed} ${c.size}, ${c.turns} turns: native ${c.expected} != wasm ${hash}`);
    failed += 1;
  }
}
if (failed) {
  console.error(`${failed} of ${list.length} cases differ`);
  process.exit(1);
}
if (casesFile) console.error(`parity: ${list.length} cases equal (${label})`);
