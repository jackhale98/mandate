# Security review (M6 note 15)

Done 2026-11-23; second pass 2026-12-03 (next section; it closes follow-ups 1 and 3 of the first). Scope: the repository, its history, the built site, CI, and the browser-side import and storage paths. Not a penetration test. The game has no backend, no accounts and no remote requests, which removes most of the usual surface; what is left is the supply chain, the build pipeline, what a hostile file or URL can do inside the page, and the browser storage.

## Second pass (2026-12-03)

Each item of M6 note 15, checked again on the head of 2026-12-03, with what changed. Progress entry: `progress/2026-12-03-security-pass.md`.

| Item | Result | Evidence |
|---|---|---|
| Secret scan, tree and history | clean | gitleaks 8.24.3 and 8.30.1, `git` mode over `--all` (904 non-merge commits with a diff; 906 non-merge commits, 176 merges in all), and again over the 77 merges whose result differs from an automatic merge (`--merges --remerge-diff`): no finding. No `.env`, key, certificate, keystore, `.npmrc` or credentials file was ever added (`git log --all --diff-filter=A`). |
| Secret scan in CI | added | `secrets` job in `ci.yml`: gitleaks 8.30.1 from its release, checked against the sha256 in the workflow, over the full history and the merges, values redacted. |
| `npm audit` | fixed, now blocking | Found 1 critical (`cross-spawn` 7.0.6, GHSA-ghv9-86vm-4v8m, command injection on Windows; dev only, via eslint) and 1 moderate (`terser` 5.51.2, GHSA-6jpm-p5cq-9q44; build only). Fixed in `web/package-lock.json` only (`cross-spawn` 7.1.2, `terser` 5.51.4; no `package.json` change). Left: 4 moderate in `vite-plugin-pwa` 2.0.0 > `workbox-build` > `glob`/`minimatch` (GHSA-3g3m-2fjr-6pw4, GHSA-g3hv-75wg-m249, GHSA-c859-jr93-m5j4), build-time only, no fixed release (npm's "fix" is a downgrade to 1.1.0). Shipped dependencies: 0. `npm audit --audit-level=high` passes. |
| `cargo audit` | clean, now blocking | cargo-audit 0.23.0, 1596 advisories, 117 crates: no vulnerability. One warning: `pin-project-lite` 0.2.17 is yanked (shipped, via `js-sys` > `futures-util`); not an advisory; a `cargo update -p pin-project-lite` is for whoever next touches `Cargo.lock`. |
| Audit in CI | blocking | `audit` job: `continue-on-error` removed; `npm audit --audit-level=high` over every web dependency (build tools included), the pixel-art tool when it gains a lockfile, `cargo audit` (fails on any vulnerability: RustSec does not grade every advisory, so there is no "high" threshold). Not in `deploy`'s `needs` (an upstream advisory turns the run red; it does not stop a fix shipping). The nightly workflow runs the same job, since advisories appear without a push. |
| Actions pinned | verified | Every `uses:` was already a commit sha; each was checked against its tag with `git ls-remote` (annotated tags peeled): all 9 match. Newer majors exist (checkout 7, cache 6, setup-node 7, upload-artifact 7, download-artifact 8, upload-pages-artifact 5, deploy-pages 5); not bumped blind, see follow-ups. |
| Token permissions | narrowed | Both workflows: `permissions: {}` at the top, and each job names what it needs: `contents: read` for the jobs that check out; `verified` only `actions: read` (it lists runs; no checkout); `deploy` only `pages: write` and `id-token: write`. `deploy` lost `contents: read` and `actions: write`: the write was for a step that deleted a stale `github-pages` artifact on a re-run; each attempt now names its own artifact (`github-pages-<run_attempt>`), which `deploy-pages` reads with the run's artifact credentials, not the token. Every checkout sets `persist-credentials: false` (no job pushes). `actionlint` 1.7.7: clean. |
| CSP | in place, checked | Built pages: landing and privacy (`script-src 'self'` plus the landing's one inline script by hash; `style-src-attr 'unsafe-inline'` for the bar chart's CSS variables), the game (`script-src 'self' 'wasm-unsafe-eval'`, `worker-src 'self'`, `img-src 'self' data:`, `connect-src 'self'`, `font-src 'self'`); `object-src 'none'`, `base-uri 'self'` on all. `spike-hub/` has none (throwaway, follow-up 4). The full e2e suite ran with every spec that imports Playwright's `test` taking the CSP guard (`e2e/csp.ts`) instead (a temporary edit, not committed): 323 passed, 75 skipped, 0 failed, no violation. |
| Save import | hardened further | See section 5, "2026-12-03". |
| Service worker scope | checked | `play/sw.js`, registered as `/mandate/play/sw.js` with scope `/mandate/play/` (the manifest's `scope` and `start_url` the same). 28 precache entries, all relative, all the build's own files; one route only, the navigation fallback to `/mandate/play/index.html` (denylist `/\/spike-/`); no runtime caching, so no cross-origin response is ever cached. The landing's `sw.js` is the retired worker that only unregisters itself. |
| Keys in the bundle | none | gitleaks `dir` over `web/dist`: no finding. A pattern grep for token formats matched only Fluent keys inside the engine (`…ask-constituency…`, `event-ask-offered`: the `sk-` pattern). No key-like assignment. Absolute URLs: the SVG/XML namespace, the project's GitHub pages (links), GitHub's privacy page (a link), React's and Workbox's error-message links, and PixiJS's banner in the spike. `fetch(` only in the module-preload helper, the engine loader (its own `.wasm`) and Workbox; no WebSocket, beacon, `eval` or `new Function`. |

## Findings

| # | Item | Severity | Status |
|---|---|---|---|
| 1 | Secrets in tree and history (513 commits, all branches) | none found | clean |
| 2 | Secrets or remote origins in the built bundle | none found | clean |
| 3 | `npm audit` (web): 4 moderate, all in `vite-plugin-pwa` > `workbox-build` > `glob`/`minimatch`, build-time only; 0 in production deps. 2026-12-03: also `cross-spawn` (critical) and `terser` (moderate), fixed | low in practice | open for the 4 moderate (no fixed release; revisit on the next `vite-plugin-pwa` release) |
| 4 | `npm audit` (`tools/pixelkit`): no dependencies, no lockfile | n/a | nothing to audit |
| 5 | `cargo audit` (cargo-audit 0.23.0, RustSec database of 1562 advisories, 115 crates in Cargo.lock) | none found | clean |
| 6 | CI actions referenced by mutable tag (`@v4`) | medium (supply chain) | fixed: pinned to commit shas |
| 7 | CI token permissions defaulted to the repository setting | low | fixed: `contents: read` at top; deploy job adds only `pages`/`id-token`. 2026-12-03: `{}` at top, per job; `deploy` without `contents` or `actions: write` |
| 8 | No dependency audit in CI | low | fixed: `audit` job, blocking since 2026-12-03, and nightly |
| 9 | No Content Security Policy | medium | fixed: meta CSP on app and landing pages |
| 10 | Service worker `autoUpdate`: the "new version" prompt (`UpdatePrompt`) was dead code, the page reloaded itself under the player, and an open app never looked for updates | medium (stale builds, mid-turn reload) | fixed: `prompt` mode, hourly and on-focus update checks |
| 11 | Save import validated hostile bytes in the app's live engine; a panic or hang would poison the running game | medium | fixed: throwaway engine, 30 s timeout |
| 12 | Save import: no cap on header size or declared save size; text fields unbounded; string input had no cap | low | fixed |
| 13 | Inline `style` attribute in the icon sprite (blocked by the new CSP) | low | fixed (class + stylesheet rule) |
| 14 | `mandate-save` inflates up to 256 MiB (`MAX_PAYLOAD_BYTES`) | low-medium | fixed 2026-12-03: 64 MiB, an inflate-ratio guard and a metadata cap (section 5) |
| 18 | No secret scanner in CI | low | fixed 2026-12-03: `secrets` job (gitleaks) |
| 19 | `deploy` held `actions: write` (to delete a stale Pages artifact) | low | fixed 2026-12-03: an artifact per attempt instead |
| 20 | Checkouts left the job token in the clone's git config | low | fixed 2026-12-03: `persist-credentials: false` |
| 21 | Pinned actions are majors behind (v4 actions run on Node 20, which GitHub is retiring) | info | open: follow-up 8 |
| 15 | Source maps are published for the game (`sourcemap: true`) | info | accepted: the source is public |
| 16 | `spike-hub/` is a throwaway page published unlinked, built separately, with no CSP | info | open: remove before release (DEC-050) |
| 17 | The CSP is a `<meta>` tag: `frame-ancestors` and reporting cannot be set, so the game can be framed by another site (clickjacking) | low | open: needs response headers (custom domain on Cloudflare, DEC-104) |

## 1. Secrets

- History: `git log --all -p` searched for `AKIA`, `ghp_`, `gho_`, `github_pat_`, `sk-`, `xox[bp]-`, `AIza`, `-----BEGIN`, and `api_key`/`secret`/`token`/`password`/`bearer` assigned a quoted value of 8+ characters. No match in added lines. No `.env`, `.pem`, `.key`, `id_rsa` or `credentials` file was ever added.
- Tree: same patterns, no match. The only token use is `GH_TOKEN: ${{ github.token }}` in the `verified` job (the job's own short-lived token).
- Bundle (`web/dist`, with source maps): no key patterns. The words "secret" and "token" appear only as game content (a topic called `secret`). The only absolute URLs are the SVG/XML namespaces, React's error-page link, `github.com/jackhale98/mandate`, and the landing page's canonical and Open Graph URLs.
- Re-run before release with a scanner (gitleaks or trufflehog) in CI; the checks above were pattern greps.

## 2. Dependencies

- Web: see rows 3 and 4. The shipped dependencies (React, ReactDOM, Zustand, Dexie, Fluent, Workbox runtime) have 0 advisories.
- Rust: `cargo audit` ran in this session (the advisory database was reachable): no vulnerabilities and no warnings. The new CI `audit` job repeats it on every push.
- Licences are covered in `THIRD_PARTY_NOTICES.md`.

## 3. CI

- Every `uses:` is pinned to a commit sha with the tag in a comment. Pins: checkout 4.3.1, cache 4.3.0, upload-artifact 4.6.2, download-artifact 4.3.0, setup-node 4.4.0, upload-pages-artifact 3.0.1, deploy-pages 4.0.5, rust-cache 2.9.3, taiki-e/install-action 2.79.15. Recommendation: add `.github/dependabot.yml` with the `github-actions` ecosystem so pins are bumped by pull request (outside this task's `OWNS`).
- Workflows use `pull_request`, never `pull_request_target`, and reference no repository secrets, so forks run with a read-only token and nothing to steal. Third-party actions run with the job's token only.
- `audit` job: runs `npm audit --omit=dev --audit-level=high`, `npm audit` (report), and `cargo audit`; `continue-on-error: true`. Make it blocking (remove that line) before the first public or store release, once it is clean or each accepted advisory is recorded with a reason. It is not in `deploy`'s `needs`. (Blocking since 2026-12-03, over every web dependency; see the second pass.)
- The `verified` fast path and every other job's behaviour are unchanged.
- Repository settings to check by hand (not visible from code): branch protection on `main`, "Require approval for first-time contributors' workflows", and Actions default token permission set to read-only.

## 4. Content security policy

The pages have a `<meta http-equiv="Content-Security-Policy">`, added at build by `web/csp.ts` (never in `vite dev`, which needs inline scripts for hot reload).

Game (`play/`): `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; worker-src 'self'; manifest-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'`.

Landing and privacy pages: the same plus `style-src-attr 'unsafe-inline'` (the front page's bar chart sets a CSS variable per bar in a style attribute), without `wasm-unsafe-eval`, `form-action 'none'`, and the landing page's one inline script is allowed by its sha-256 (computed at build, so it cannot drift).

What was found, not guessed:
- No remote origin is needed. The code makes no `fetch`, WebSocket or beacon call; the engine `.wasm` is loaded from the site itself (`connect-src 'self'`). No web fonts (system fonts only) and no remote images.
- `'wasm-unsafe-eval'` is needed to compile WebAssembly. It does not permit `eval` or `new Function` (none in the bundle).
- Workers (`engine.worker`, `town.worker`) are same-origin module workers; no `blob:` workers.
- `data:` images: kept for the icon and inlined small assets.
- `style-src 'self'` with no `'unsafe-inline'`: the only inline style attribute (the icon sprite) was changed to a class. React and the renderers set styles through the CSSOM, which the policy allows.
- Limits of a meta policy: it governs the document only (workers load under their own, absent, policy); it cannot set `frame-ancestors`, `report-uri` or `sandbox`.
- Check: `e2e/csp.ts` is a Playwright `test` that fails any test on a CSP violation (`securitypolicyviolation` event or Chrome's "Refused to..." console message). `smoke`, `main-screen`, `run-transfer` and `landing` specs use it. Use it in new specs that touch new features (a new inline style or a new origin will fail there first).

## 5. Save import

Path: `RunTransfer.tsx` (file picker, drag and drop) > `persistence/runFile.ts` `decodeRunFile` > engine validation > `IndexedDbStore.putRun`.

Already in place: a 64 MiB file cap checked on `file.size` before reading; magic line, strict UTF-8, JSON header with a shape check (`checkHeader`: types, run id must be hex, mode and status enums), format version ("too-new" before anything else), declared length and CRC-32 of the save, engine integrity hash and version/migration checks, header-matches-save check, no rewinding an Ironman run; all failures are `RunImportError`s shown as a message (Fluent `ui-import-error-*`), nothing is stored until all pass. Nothing from a file is rendered as HTML: names and ids are React text; `innerHTML` is used in one place, with constant strings.

Added: header cap (16 KiB); declared save cap (40 MiB) checked before any decoding; base64 length must equal what the header declares (checked before decoding, so no allocation of a lying size); text fields capped at 200 characters; the size cap now covers string input; validation runs in a throwaway engine (`validateInProbe`) which is terminated afterwards, with a 30 s timeout, so a panic, an out-of-memory or a hang costs one disposable worker and not the running game (previously the shared engine loaded the bytes, and a panic left it unusable until reload). Tests: `runFile.hostile.test.ts` (oversized, lying header, truncated at every 7th byte, random binary, UTF-16, nested JSON bomb, hostile names, probe timeout and terminate).

**2026-12-03: the engine's own line** (`crates/mandate-save/src/lib.rs`, `tests/hostile.rs`). Measured first (release `mandate-cli run --save`, large worlds): 100 turns 15.6 MB inflated / 3.0 MB compressed; 400 turns 18.8 / 3.5 MB; 1,000 turns (about twenty years) 24.1 / 4.3 MB; the fixtures 4.0 to 8.0 MB. Inflate ratio 4.1 to 5.6 everywhere. So:
- `MAX_PAYLOAD_BYTES` 256 MiB → 64 MiB (2.8 times the 1,000-turn save);
- `MAX_INFLATE_RATIO` 32 (about six times the largest real ratio) above `MIN_RATIO_CHECKED_BYTES` (1 MiB): the inflate stops at `inflate_limit(compressed)`, so a bomb costs at most 32 times its own size and never more than 64 MiB (16 MiB of spaces deflate to about 16 KB and are refused at 1 MiB);
- `MAX_META_BYTES` 64 KiB, checked before the metadata is read (a real one is about 430 bytes);
- a new `SaveError::TooLarge`, whose text says "malformed" so `classifyEngineError` shows it as a corrupted file;
- web caps lowered to match: `MAX_SAVE_BYTES` 40 → 16 MiB, `MAX_RUN_FILE_BYTES` 64 → 24 MiB (about four times the largest real save).
Checked and left as they are: serde_json's recursion limit (128) holds on the migration path (`Value`), and it skips an unread key without recursing (200,000 levels: a clean error, no stack overflow); numbers out of range (`1e999999`, an integer past `u64`, a negative or fractional count) and a million-element array or a 4 MiB string where a number belongs are `Data` errors. Fuzz-ish tests (fixed seeds): 300 truncated, bit-flipped or random files; 144 payloads mutated at random nodes with a correct hash, 120 in the current format and 24 in v27 (which runs 17 migrations), each then started with `Engine::from_state` when it decodes: no panic anywhere (125 refused by decode, 19 loaded). Not covered: `rebuild_terrain` and the first turns after loading such a state (the web probe still contains a panic there).

The first pass's note, kept for its reasoning:

Decoder guard for a follow-up (`crates/mandate-save/src/lib.rs`, not edited here): `decode_with_log` inflates with `MAX_PAYLOAD_BYTES = 256 MiB`. A valid deflate stream of that size fits in a 40 MiB file only at about 6:1, and zeros compress about 1000:1, so a ~260 KB file can make the engine allocate 256 MiB for the inflate plus `serde_json::Value` (several times that) in WASM, which can exhaust a phone's memory. Suggest: lower the cap to a measured multiple of the largest real save (measure the largest real save inflated, then set the cap at a few times that), check `payload_hash` (already done after inflate) and add an inflated-to-compressed ratio guard; and bound JSON depth and collection sizes during `from_value` (serde_json already limits recursion at 128). Also confirm `Engine::from_state` has no panicking path for a state with valid hash but inconsistent content (a hostile author can compute the hash); a fuzz test over mutated saves would settle this. The web side now survives such a panic.

## 6. Service worker and storage

- Scope: the game's worker is `play/sw.js`, scope `play/` (manifest `scope` and `start_url` the same). It precaches the build's own files (25 entries, about 9.5 MB: js, css, html, wasm, png, svg) and has no runtime caching rules, so nothing cross-origin is ever cached. Navigations fall back to `play/index.html`; `/spike-` paths are denied.
- `web/landing/public/sw.js` (the landing root) is a retired worker that only removes the pre-DEC-083 caches and unregisters itself; nothing registers it.
- Updates (the stale build the owner saw): the cause was `registerType: "autoUpdate"`: the new worker skipped waiting, took over and reloaded the page by itself, and the check for a new worker happens only when a page loads, so an installed app left open or resumed from the background stayed on the old build for as long as it lived; `UpdatePrompt` never showed because `onNeedRefresh` is not called in that mode. Now: `registerType: "prompt"`, `clientsClaim: true` (first install controls at once so offline works after one visit). A new build waits, the banner "A new version is ready. Reload" appears (existing component and Fluent keys), the player taps Reload, the worker activates and the page reloads. The app asks for an update every hour and whenever it returns to the foreground. Players on the old `autoUpdate` worker get one automatic reload when they receive this build; after that, the prompt. Not covered by an automated test (a service worker update needs two builds); verify by hand: deploy twice, keep the app open, expect the banner.
- Stored in the browser (also in the privacy page):
  - IndexedDB `mandate`: `runs` (saves: bytes plus metadata), `checkpoints` (Story-mode), `settings` (a random `device_id`).
  - IndexedDB `mandate-town-plans`: cached street layouts, newest 8.
  - localStorage: `mandate.mapLayer`, `mandate.pocketTab`, `mandate.pocketDocked`, `mandate.mapScope` (display choices).
  - Cache Storage: Workbox precache of the game's files, plus the worker registration.
  - No cookies, no sessionStorage. The landing page reads the `mandate` database's run list (read-only, never creates it).

## 7. XSS surface

- `dangerouslySetInnerHTML`, `eval`, `new Function`, `document.write`: none in `web/src` (tests excluded) or the built bundle.
- `innerHTML`: `hub/hubView.ts` sets a constant SVG string chosen from a closed set of marker names; `TownStreet.tsx` inserts the icon sprite built from constant glyph tables. No player text reaches either.
- Fluent: arguments go through `@fluent/bundle` into React text nodes (escaped by React); no argument is rendered as markup. Player-typed text (the seed field accepts digits only; town names come from the generator; the bug-report description is written into a JSON file) is never inserted as HTML. A hostile `.mandate` file's town name is shown as text and slugged for the file name.
- Open redirects and links: the two new links use a fixed relative URL and `rel="noopener"`.

## Follow-ups (owner or other tasks)

1. ~~`mandate-save` decode guard, as in section 5.~~ Done 2026-12-03.
2. `.github/dependabot.yml` for Actions, npm and cargo (outside `.github/workflows/`, so not in the 2026-12-03 task's scope).
3. ~~Make the `audit` job blocking; add a secret scanner (gitleaks) to CI.~~ Done 2026-12-03.
4. Remove `spike-hub` before release.
5. Headers (`frame-ancestors`, HSTS, `Permissions-Policy`) arrive with the custom domain on Cloudflare (DEC-104).
6. A manual deploy-twice check of the update banner.
7. A "delete all my data" button (also for privacy; see `LEGAL_GROUNDWORK.md`).
8. Bump the pinned actions to their current majors (Node 24) in one deliberate change, run on a branch first: checkout, cache, setup-node, upload- and download-artifact, upload-pages-artifact and deploy-pages each changed inputs or behaviour across those majors.
9. Watch the first deploy after 2026-12-03 (the deploy job's narrower token and per-attempt artifact name could not be run here), and the first `secrets` and `audit` runs.
10. `pin-project-lite` 0.2.17 is yanked: `cargo update -p pin-project-lite` with the next `Cargo.lock` change.
