// Checks the paths and commands the architecture and development docs quote.
// Usage: node scripts/check-docs.mjs [--cli <mandate-cli binary>] [doc.md ...]
//
// Paths: every repo path in a code span, a fenced block or a link must exist
// (git's file list, or a folder of it; `{a,b}` and `*` expand, `<x>` and `…`
// match one path segment). A path is tried from the repo root and from the
// folders docs abbreviate from (`mandate-sim/src/…` is under `crates/`,
// `arcs/flood.jsonc` under `content/base/`, `e2e/…` under `web/`); a bare
// file name must exist somewhere. Generated and git-ignored outputs
// (`target/`, `web/src/engine/pkg/`) are not checked, nor names in IGNORE.
//
// Commands: `mandate-cli` invocations (`cargo run … -p mandate-cli -- …`,
// `target/*/mandate-cli …`, the `... -- <sub>` shorthand) must name real
// subcommands and only flags their `--help` lists; `cargo … -p <crate>` a
// crate of the workspace and `--features` features it has; `npm run <x>` a
// script of web/ or tools/pixelkit/; `scripts/<x> --flag` a flag the script
// mentions. Needs a built mandate-cli for the first (`--cli`, else
// $CARGO_TARGET_DIR or target, debug then release); without one those are
// skipped with a notice. Exit 1 on any finding.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
process.chdir(root);

const DOCS = [
  "AGENTS.md",
  "docs/architecture/OVERVIEW.md",
  "docs/architecture/DATA_MODEL.md",
  "docs/development/AGENT_CONTEXT.md",
  "docs/development/EXTENDING.md",
  "docs/development/TEST_STRATEGY.md",
];

const EXT = /\.(rs|ts|tsx|mjs|js|jsonc|json|ftl|md|sh|toml|yml|yaml|css|html|mndt|png)$/;
const ROOTS = /^(crates|content|web|docs|scripts|tools|tests|\.github|landing|e2e|src|art|mandate-[a-z]+|arcs|asks|locale|layout|policies|policy_families|conversations|constitutions|hub|render|screens|components|engine|persistence|places|dev|interior|map|state|i18n|layoutV2|lab|doctor|bots|audit|narrative|economy|characters|policy|player|politics|talk|arcs)\//;
// Example names in commands and prose, not files of the repo.
const IGNORE = new Set([
  "mandate-report-7311-2026-11-19.json", "report.json", "turn12.mandate",
  "corpus.jsonl", "corpus.md", "counts.json", "raw.jsonl", "bots.json",
  "/tmp/corpus", "/tmp/corpus/corpus.jsonl", "sw.js", "play/sw.js",
  "content.schema.json", // generated into content/schemas/ (checked by path there)
  "arcs/crossing.jsonc", // EXTENDING's worked example arc, not in the base pack
]);

const args = process.argv.slice(2);
let cli = null;
const files = [];
for (let i = 0; i < args.length; i++) {
  if (args[i] === "--cli") cli = args[++i];
  else files.push(args[i]);
}
const docs = files.length ? files : DOCS;

const tracked = execFileSync("git", ["ls-files", "-co", "--exclude-standard"], { encoding: "utf8" })
  .split("\n").filter(Boolean);
const trackedSet = new Set(tracked);
const dirs = new Set();
for (const f of tracked) {
  const parts = f.split("/");
  for (let i = 1; i < parts.length; i++) dirs.add(parts.slice(0, i).join("/"));
}
const basenames = new Set(tracked.map((f) => path.basename(f)));
const exists = (p) => trackedSet.has(p) || dirs.has(p);
const ignored = (p) => {
  try {
    execFileSync("git", ["check-ignore", "-q", p]);
    return true;
  } catch {
    return false;
  }
};

function expand(p) {
  const m = p.match(/\{([^{}]*)\}/);
  if (!m) return [p];
  return m[1].split(",").flatMap((alt) => expand(p.replace(m[0], alt)));
}
function toRegex(p) {
  const esc = p.replace(/[.+^$()|[\]\\]/g, "\\$&");
  return new RegExp("(^|/)" + esc.replace(/\*\*/g, "\u0000").replace(/\*/g, "[^/]*")
    .replace(/<[^>/]*>|…|\bNNN\b/g, "[^/]+").replace(/\u0000/g, ".*") + "$");
}
// A path exists from the root, or as the tail of a tracked path (docs
// abbreviate: `mandate-sim/src/…`, `arcs/flood.jsonc`, `e2e/…`); a bare
// file name exists somewhere.
const all = [...tracked, ...dirs];
function pathOk(p) {
  p = p.replace(/^\.\//, "").replace(/\/$/, "");
  if (exists(p)) return true;
  const re = toRegex(p);
  return all.some((f) => re.test(f));
}
function ignoredAnywhere(p) {
  p = p.replace(/^\.\//, "").replace(/\/$/, "");
  return [p, `web/src/${p}`, `web/${p}`].some((q) => ignored(q) || ignored(`${q}/x`));
}

const findings = [];
const note = (doc, line, msg) => findings.push(`${doc}:${line}: ${msg}`);

function candidates(token) {
  let t = token.replace(/^[("'[]+/, "").replace(/[)"',;:.\]]+$/, "");
  t = t.replace(/#.*$/, "").replace(/:\d+$/, "");
  if (!t || t.includes("::") || /^https?:/.test(t) || t.startsWith("@")) return [];
  if (/^[/~$<.]/.test(t) && !t.startsWith("./")) return [];
  if (/^[\w-]*<[^>]*>/.test(t)) return []; // a name pattern (`mandate-report-<seed>.json`)
  if (/^(target|target-[^/]*|dist|node_modules)(\/|$)/.test(t)) return [];
  if (IGNORE.has(t)) return [];
  if (!ROOTS.test(t) && !EXT.test(t)) return [];
  if (!/^[\w.@{},*<>…/-]+$/.test(t)) return [];
  return [t];
}

// mandate-cli: subcommands and flags from --help, cached.
const helpCache = new Map();
function cliBin() {
  if (cli !== null) return cli && existsSync(cli) ? cli : null;
  const t = process.env.CARGO_TARGET_DIR || "target";
  for (const p of [`${t}/debug/mandate-cli`, `${t}/release/mandate-cli`]) if (existsSync(p)) return (cli = p);
  cli = "";
  return null;
}
function help(sub) {
  const k = sub.join(" ");
  if (!helpCache.has(k)) {
    let out = null;
    try {
      out = execFileSync(cliBin(), [...sub, "--help"], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
    } catch {
      out = null;
    }
    helpCache.set(k, out);
  }
  return helpCache.get(k);
}
function subcommands(text) {
  const m = text.split(/\nCommands:\n/)[1];
  if (!m) return [];
  return m.split(/\n\n/)[0].split("\n").map((l) => l.trim().split(/\s+/)[0]).filter(Boolean);
}
let cliSkipped = 0;
function checkCli(doc, line, words) {
  if (!cliBin()) {
    cliSkipped++;
    return;
  }
  const sub = [];
  let text = help([]);
  let i = 0;
  for (; i < words.length; i++) {
    const w = words[i];
    if (w.startsWith("-")) break;
    const subs = subcommands(text);
    if (!subs.length) break;
    if (!subs.includes(w)) {
      note(doc, line, `mandate-cli ${[...sub, w].join(" ")}: no such subcommand (has: ${subs.join(", ")})`);
      return;
    }
    sub.push(w);
    text = help(sub);
  }
  for (const w of words.slice(i)) {
    if (!/^--?[a-z]/.test(w)) continue;
    const flag = w.split("=")[0];
    const re = new RegExp(`(^|[\\s,\\[])${flag.replace(/[-]/g, "\\-")}([\\s,=<\\]]|$)`, "m");
    if (!re.test(text)) note(doc, line, `mandate-cli ${sub.join(" ")}: no flag ${flag}`);
  }
}

const crates = new Map(
  tracked.filter((f) => /^crates\/[^/]+\/Cargo\.toml$/.test(f)).map((f) => [f.split("/")[1], readFileSync(f, "utf8")]),
);
const pkgScripts = (dir) => Object.keys(JSON.parse(readFileSync(`${dir}/package.json`, "utf8")).scripts || {});

function checkCommand(doc, line, cmd, context) {
  const words = cmd.trim().split(/\s+/);
  const stop = words.findIndex((w) => ["|", ">", "&&", ";", "#", "2>&1", "||"].includes(w) || w.startsWith(">"));
  const ws = stop < 0 ? words : words.slice(0, stop);
  // cargo … -p <crate> [--features f]
  if (ws[0] === "cargo" || ws.includes("cargo")) {
    const c = ws.indexOf("cargo");
    const dd = ws.indexOf("--");
    const own = dd < 0 ? ws.slice(c) : ws.slice(c, dd);
    for (let i = 0; i < own.length; i++) {
      if (own[i] === "-p" || own[i] === "--package") {
        const name = own[i + 1];
        if (!crates.has(name)) note(doc, line, `cargo: no crate ${name}`);
        const f = own.indexOf("--features");
        if (f >= 0 && crates.has(name)) {
          for (const feat of own[f + 1].split(",")) {
            if (!new RegExp(`^${feat}\\s*=`, "m").test(crates.get(name))) note(doc, line, `cargo: ${name} has no feature ${feat}`);
          }
        }
      }
    }
    const p = own.indexOf("-p");
    if (p >= 0 && own[p + 1] === "mandate-cli" && dd >= 0) checkCli(doc, line, ws.slice(dd + 1));
    return;
  }
  const bin = ws.findIndex((w) => /(^|\/)mandate-cli$/.test(w));
  if (bin >= 0) return checkCli(doc, line, ws.slice(bin + 1));
  if ((ws[0] === "..." || ws[0] === "…") && ws[1] === "--") return checkCli(doc, line, ws.slice(2));
  const npm = ws.indexOf("npm");
  if (npm >= 0 && ws[npm + 1] === "run") {
    const name = ws[npm + 2];
    const dir = /pixelkit/.test(context) ? "tools/pixelkit" : "web";
    if (!pkgScripts(dir).includes(name)) note(doc, line, `npm run ${name}: no such script in ${dir}/package.json`);
    return;
  }
  const s = ws.findIndex((w) => /^scripts\/[\w.-]+\.(sh|mjs)$/.test(w));
  if (s >= 0 && existsSync(ws[s])) {
    const text = readFileSync(ws[s], "utf8");
    for (const w of ws.slice(s + 1)) {
      if (/^--[a-z]/.test(w) && !text.includes(w.split("=")[0])) note(doc, line, `${ws[s]}: no flag ${w}`);
    }
  }
}

for (const doc of docs) {
  const lines = readFileSync(doc, "utf8").split("\n");
  let fence = false;
  lines.forEach((text, n) => {
    const line = n + 1;
    if (/^\s*```/.test(text)) {
      fence = !fence;
      return;
    }
    const spans = fence ? [text] : [...text.matchAll(/`([^`]+)`/g)].map((m) => m[1]);
    if (!fence) for (const m of text.matchAll(/\]\(([^)\s]+)\)/g)) {
      if (!/^(https?:|#|mailto:)/.test(m[1])) {
        const target = path.normalize(path.join(path.dirname(doc), m[1].replace(/#.*$/, "")));
        if (!existsSync(target)) note(doc, line, `broken link ${m[1]}`);
      }
    }
    for (const span of spans) {
      // Commands.
      if (/(^|\s)(cargo|npm|npx|node|scripts\/|target\/\S*mandate-cli|mandate-cli|\.\.\. --|… --)/.test(span)) {
        const cmd = span.replace(/^\s*(cd [^&]+&&\s*)+/, (m) => m).replace(/^\$\s*/, "");
        for (const part of cmd.split(/&&/)) checkCommand(doc, line, part, text);
      }
      // Paths.
      if (fence && /^\s*[{"/]/.test(span)) continue; // JSON in an example block
      for (const token of span.split(/\s+/)) {
        for (const t of candidates(token)) {
          for (const p of expand(t)) {
            if (pathOk(p)) continue;
            if (ignoredAnywhere(p)) continue;
            note(doc, line, `no such path ${p}`);
          }
        }
      }
    }
  });
}

if (cliSkipped) console.log(`check-docs: ${cliSkipped} mandate-cli commands not checked (no built mandate-cli; pass --cli)`);
for (const f of findings) console.log(f);
console.log(`check-docs: ${docs.length} docs, ${findings.length} findings`);
process.exit(findings.length ? 1 : 0);
