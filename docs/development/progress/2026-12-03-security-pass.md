# Security pass (M6 note 15, second pass)

**Date:** 2026-12-03
**Status:** done. Every item of note 15 checked again on the head of 2026-12-03; findings and evidence in `docs/development/SECURITY_REVIEW.md` ("Second pass"). Determinism (DEC-041) untouched: the save format, the state and its hash are unchanged; only how much a file may claim before it is refused.

## What changed

- **CI** (`.github/workflows/ci.yml`, `nightly.yml`): the token has no permission by default (`permissions: {}`), each job names its own (`contents: read` where it checks out; `verified` `actions: read`; `deploy` only `pages: write` and `id-token: write`). The deploy's re-run fix no longer needs `actions: write`: each attempt uploads `github-pages-<run_attempt>` and `deploy-pages` deploys that name. Checkouts keep no token (`persist-credentials: false`). The `audit` job is blocking (`npm audit --audit-level=high` over every web dependency, `cargo audit`) and runs nightly too. A new `secrets` job runs gitleaks 8.30.1 (release tarball checked against a sha256 in the workflow) over the whole history and the merges, redacted. Every action sha was checked against its tag with `git ls-remote`; all 9 match. `actionlint` 1.7.7 passes on both files.
- **Dependencies** (`web/package-lock.json` only): `cross-spawn` 7.0.6 → 7.1.2 (a critical advisory, Windows command injection; dev, via eslint) and `terser` 5.51.2 → 5.51.4 (moderate; build). `npm audit --audit-level=high` passes; 4 moderate build-only advisories under `vite-plugin-pwa` 2.0.0 have no fixed release. `cargo audit`: no vulnerability; `pin-project-lite` 0.2.17 is yanked (a warning).
- **Save import** (`crates/mandate-save`): `MAX_PAYLOAD_BYTES` 256 → 64 MiB, measured against real saves (a large world: 15.6 MB inflated at 100 turns, 18.8 MB at 400, 24.1 MB at 1,000); an inflate-ratio guard (`MAX_INFLATE_RATIO` 32 above 1 MiB; real saves inflate 4.1 to 5.6 times), so a bomb stops at `inflate_limit`; `MAX_META_BYTES` 64 KiB checked before the metadata is read; `SaveError::TooLarge` ("save file is malformed: …", which the web import shows as a corrupted file). Web caps lowered to match (`web/src/persistence/runFile.ts`: save 40 → 16 MiB, file 64 → 24 MiB).
- **Tests** (`crates/mandate-save/tests/hostile.rs`, 7): a real save inside every limit; metadata over its cap; a 1000:1 bomb with a correct hash; 200,000 levels of nesting (current format and v27, which migrates); numbers out of range and huge arrays and strings where a number belongs; 300 truncated, bit-flipped and random files; 144 payloads mutated at random nodes with a correct hash (120 current, 24 v27), each started with `Engine::from_state` when it decodes. No panic anywhere.

## Checked, no change

- Secrets: gitleaks 8.24.3 and 8.30.1 over `--all` (904 commits with a diff) and the 77 merges that differ from an automatic merge: none. No key or credentials file ever added. The built `dist`: gitleaks none; token-pattern grep matched only Fluent keys in the engine (`sk-` in `…ask-…`).
- CSP (`web/csp.ts`, injected at build): present on the landing, privacy and game pages, none on `spike-hub/` (throwaway, to remove before release).
- Service worker: `/mandate/play/sw.js`, scope `/mandate/play/`; 28 relative precache entries; one navigation route; no runtime caching.

## Results

| Check | Result |
|---|---|
| `cargo test -p mandate-save` | 163 passed, 1 ignored (as before) |
| `cargo test -p mandate-save --test hostile` | 7 passed (about 27 s) |
| web `typecheck`, `lint`, `npm test` | pass; 618 passed, 7 skipped |
| `npm run build`, engine size | pass; 9,874,257 bytes raw (budget 9,961,472) |
| Playwright, full suite, CSP guard on every spec importing `test` | 323 passed, 75 skipped (the suite's own phone/desktop skips), 0 failed, 0 CSP violations; 40 min on 2 workers. The guard (`e2e/csp.ts`) was put on the 48 specs that import Playwright's `test` and lacked it (18 have it), for this run only |
| `scripts/check.sh fast` | 6 passed (fmt, clippy, content validate, seeds, generated, docs) |
| `actionlint` 1.7.7 | clean |

## Not done

- Bumping the actions to their current majors (Node 24): one deliberate change, tried on a branch (SECURITY_REVIEW follow-up 8).
- `.github/dependabot.yml` (outside `.github/workflows/`).
- The deploy job's narrower token and per-attempt artifact name, and the new `secrets` job, have not run on GitHub: watch the first runs.
