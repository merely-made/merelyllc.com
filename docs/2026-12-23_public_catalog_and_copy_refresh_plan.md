# Public catalog, relationship graph, and copy refresh

**Status (2026-12-23):** ruled; ready for execution.

## Purpose

`merelyllc.com` lags behind the November and December 2026 workspace splits,
the MPL-2.0 relicensing of `mere`, `turnstone`, and `woodshed`, and the current
33-repository public `merely-made` GitHub roster. Because `.github/workflows/pages.yml`
runs `scripts/refresh-public-metadata.ps1` on every deploy, the 12 public
repositories missing from `content/repositories.toml` already appear on the
live `/repos/` page through `reconcile_live_github_repositories` as uncurated
`tool` or `maintained-fork` fallback cards with zero graph edges. Several
showcase and homepage lines also carry pre-split technical descriptions or
commercial-sounding slogans rather than plain, experimental hobbyist project
descriptions.

## Rulings (2026-12-23)

- **R1 (Site surfaces):** Refresh the repository catalog
  (`content/repositories.toml`), relationship graph (`content/relations.toml`),
  migration ledger (`ops/org-migration.toml`), reduced GitHub metadata cache
  (`content/github-metadata.json`), and showcase/homepage copy
  (`content/showcases.toml`, `src/pages/home.rs`). Leave `content/specs.toml`,
  `content/spec-results/`, `content/devices.toml`,
  `content/retinue-package-index*.toml`, `content/retinue-traces/`, and
  `content/trails/` untouched.
- **R2 (Public repository roster):** Curate all 33 public `merely-made` GitHub
  repositories in `content/repositories.toml` (adding the 8 missing owned
  libraries, `mer3ly.net`, and the 3 maintained forks `bole`, `didgeridoo`, and
  `p2mere`) so zero live cards fall back to uncurated GitHub synthesis. Private
  `merely-made/soothsayer` stays excluded (`Authority::validate` rejects
  non-public entries).
- **R3 (Showcase and homepage copy):** Keep the 7 showcase slots (`genet`,
  `turnstone`, `woodshed`, `knot-editor`, `cleromancy`, `isocosm`, `mere`), fix
  stale technical and license facts, and dial back pitch-style lines in
  `content/showcases.toml`, `src/pages/home.rs`, and `content/repositories.toml`
  toward experimental hobbyist framing ("I wanted to see the web browser of my
  dreams, and the rest came out of commitments from that"). Leave `live_url`
  unset on showcase cards in this pass.
- **R4 (Execution posture):** Commit this ruled plan under `docs/` and hand off
  execution to a fresh session.

## Implementation seams and invariants

### 1. Migration ledger (`ops/org-migration.toml`)

`Authority::validate` (`src/repositories/authority.rs`) requires every
`[[repository]]` in `content/repositories.toml` to have a matching
`[[migration]]` record with the same `id` and `current_slug == github_slug`.

- Narrow `mer3ly.source_aliases` from
  `["merely-made/mer3ly.net", "merely-made/mer3ly-net"]` to
  `["merely-made/mer3ly-net"]` so `merely-made/mer3ly.net` can stand as its own
  `already-in-org` record without changing the `tests/m4_repositories.rs` ban on
  the retired hyphenated slug `"merely-made/mer3ly-net"`.
- Append two post-migration `[[migration]]` records using the established
  post-review posture (`disposition = "already-in-org"`, `visibility = "public"`,
  `default_branch = "main"`,
  `provenance_status = "not-assessed-in-historical-migration"`,
  `sensitive_information_status = "not-assessed-in-historical-migration"`,
  `publication_gate_status = "not-applicable"`,
  `packages_status = "not-inventoried"`):
  - `id = "scenograph"`, `current_slug = "merely-made/scenograph"`,
    `target_slug = "merely-made/scenograph"`, `classification = "platform"`,
    `batch = "platform"`, `head` from current `origin/main`
    (`6d29716aeb167d8f94237dd5fa1d239315cc7867` at plan time),
    `license_status = "MPL-2.0"`, `pages_status = "none"`,
    `actions_workflows = 0`.
  - `id = "mer3ly-net"`, `current_slug = "merely-made/mer3ly.net"`,
    `target_slug = "merely-made/mer3ly.net"`, `classification = "product"`,
    `batch = "infrastructure"`, `head` from current `origin/main`
    (`f5cc156df53823d623eb4dee78687d9f5dfba19e` at plan time),
    `license_status = "MPL-2.0"`, `pages_status = "github-actions"`,
    `actions_workflows = 1`.
- Preserve existing migration IDs `boa-fork` (`merely-made/bole`),
  `piccolo-fork` (`merely-made/didgeridoo`), and `p2panda-fork`
  (`merely-made/p2mere`). `content/specs.toml`, `content/spec-results/`, and
  `scripts/spec-atlas/build.py` key spec claims by `boa-fork` and
  `piccolo-fork`.

### 2. Public repository catalog (`content/repositories.toml`, 21 to 33 records)

Add 12 `public = true` records matching `ops/org-migration.toml`:

| `id` | `github_slug` | `name` | `class` | `status` | `license` | `homepage` |
| --- | --- | --- | --- | --- | --- | --- |
| `armillary` | `merely-made/armillary` | `Armillary` | `foundation` | `active` | `MPL-2.0` | `https://github.com/merely-made/armillary` |
| `cambium` | `merely-made/cambium` | `Cambium` | `platform` | `active` | `MPL-2.0` | `https://github.com/merely-made/cambium` |
| `distillery` | `merely-made/distillery` | `Distillery` | `platform` | `prototype` | `MPL-2.0` | `https://github.com/merely-made/distillery` |
| `dramatis` | `merely-made/dramatis` | `Dramatis` | `platform` | `active` | `MPL-2.0` | `https://github.com/merely-made/dramatis` |
| `inker` | `merely-made/inker` | `Inker` | `platform` | `active` | `MPL-2.0` | `https://github.com/merely-made/inker` |
| `scenograph` | `merely-made/scenograph` | `Scenograph` | `platform` | `active` | `MPL-2.0` | `https://github.com/merely-made/scenograph` |
| `seiche` | `merely-made/seiche` | `Seiche` | `foundation` | `active` | `MPL-2.0` | `https://github.com/merely-made/seiche` |
| `wgpu-cue` | `merely-made/wgpu-cue` | `wgpu-cue` | `foundation` | `active` | `MPL-2.0` | `https://github.com/merely-made/wgpu-cue` |
| `mer3ly-net` | `merely-made/mer3ly.net` | `mer3ly.net` | `product` | `active` | `MPL-2.0` | `https://mer3ly.net/` |
| `boa-fork` | `merely-made/bole` | `Bole` | `maintained-fork` | `active` | `Unlicense OR MIT` | `https://github.com/merely-made/bole` |
| `piccolo-fork` | `merely-made/didgeridoo` | `Didgeridoo` | `maintained-fork` | `active` | `MIT OR CC0-1.0` | `https://github.com/merely-made/didgeridoo` |
| `p2panda-fork` | `merely-made/p2mere` | `p2mere` | `maintained-fork` | `active` | `MIT OR Apache-2.0` | `https://github.com/merely-made/p2mere` |

Update existing records in `content/repositories.toml`:

- Change `license` from `"MIT OR Apache-2.0"` to `"MPL-2.0"` on `mere`,
  `turnstone`, and `woodshed` (`cleromancy` and `isocosm` retain root
  `"MIT OR Apache-2.0"`).
- Refresh stale or overly corporate summaries:
  - `mer3ly`: describe the public project site, spec roadmap, hardware build
    notes, and repository map rather than calling it a "company site".
  - `mere`: describe the five-crate linked-data and graph engine
    (`mere-records`, `mere-linked`, `mere-jsonld`, `mere-query`,
    `mere-projections`) after the host, UI, storage, and transport splits.
  - `graphshell`: remove `"plus Cambium, the shared interface toolkit"` now
    that `cambium` and `scenograph` live in their own repositories.
  - `cleromancy`: reflect Cambium alongside Graphshell.
  - `emblem`: cover both `emblem` (IconVG) and `pictograph` (recolorable vector
    art).
  - `smolweb` (`Errand`): include Gemini, Gopher, Scroll, and Finger beside
    Misfin, Spartan, Nex, and Guppy.
  - `retinue`: keep the experimental framing aligned with its current scope
    (Reticulum, LXMF, radio protocols, firmware, and Signalman).

### 3. Relationship graph (`content/relations.toml`)

Every derived edge must match live `Cargo.toml` git dependencies (checked across
root and sub-workspace manifests before committing), and every rendered text
field must obey `scan_public_text_policy` (`src/artifact/policy.rs`), which
rejects any `https://github.com/<owner>/<repo>` URL outside `merely-made`'s
approved public slugs. Name upstream fork origins in plain prose rather than
external GitHub URLs.

Preserve the `/projects/mere/` Scenograph projection proof contracts
(`src/projection_proof.rs`, `crates/repo-graph/src/portable.rs`,
`tests/m7_showcase.rs`, `scripts/smoke-site.mjs`):

1. Keep exact edge IDs `turnstone-hosts-mere` (`turnstone -> mere`, `host_for`,
   `curated`) and `turnstone-depends-on-mere` (`turnstone -> mere`,
   `depends_on`, `derived`).
2. Keep at least one outgoing `depends_on` edge from `mere` so
   `"Fold Mere dependencies"` creates an active `sceno::Fold` group. Live
   `mere/Cargo.toml` depends on `eidetic`, `dramatis`, and `murm`
   (`mere-depends-on-eidetic`, `mere-depends-on-dramatis`,
   `mere-depends-on-murm`).
3. Remove pre-split edges that are no longer true in live manifests (such as
   `mere-depends-on-knot-editor`, `mere-depends-on-genet`,
   `mere-depends-on-netrender`, `mere-depends-on-retinue`,
   `mere-depends-on-emblem`, `mere-renders-with-genet`, and any app-to-`mere`
   edge where neither root nor sub-workspace `Cargo.toml` depends on `mere`,
   such as `woodshed-depends-on-mere`).
4. Update remaining `2026-09` pre-split `evidence` sentences so Cambium,
   Scenograph, Inker, Seiche, Dramatis, Eidetic, and Murm are attributed to
   their actual repositories, with `verified_on = "2026-12-23"`.
5. Add concise single-sentence derived/curated edges connecting the newly
   curated repositories (`cambium`, `scenograph`, `inker`, `seiche`, `dramatis`,
   `armillary`, `distillery`, `wgpu-cue`, `mer3ly`, `mer3ly-net`, `boa-fork`,
   `piccolo-fork`, `p2panda-fork`) to their primary architectural dependencies
   and consumers. Keep edge count and `evidence` length bounded so `/repos/`
   stays well inside `320 KiB` raw (`tests/m4_repositories.rs`) and `64 KiB`
   gzip first-load (`tests/m5_repo_graph.rs`).

### 4. Showcases and homepage copy (`content/showcases.toml`, `src/pages/home.rs`, `tests/m7_showcase.rs`)

- Keep the 7 showcase IDs and ordering (`genet`, `turnstone`, `woodshed`,
  `knot-editor`, `cleromancy`, `isocosm`, `mere`) enforced by
  `tests/m7_showcase.rs` and `scripts/smoke-site.mjs`.
- Update `source_license = "MPL-2.0"` on `turnstone` (primary plus
  `turnstone-2` and `turnstone-3`), `woodshed`, and `mere` so
  `ShowcaseManifest::validate` (`src/repositories/showcases.rs`) agrees with
  `content/repositories.toml`. Update `tests/m7_showcase.rs:131` from
  `assert!(mere.contains("License: MIT OR Apache-2.0."));` to
  `assert!(mere.contains("License: MPL-2.0."));`.
- Fix stale claims and dial back slogan tone in `content/showcases.toml`:
  - `genet`: replace `"runs its own CSS and layout on a fork of Taffy"` and
    `"Piccolo for Lua"` with current architecture (Buckram CSS, Livery layout,
    Netrender on Vello and wgpu, and optional script engines Vano, Bole, or
    Didgeridoo for Lua, alongside scriptless builds).
  - `knot-editor`: replace `"Peer-to-peer sync for your writing. Never pay for
    sync again."` with plain experimental copy about local-first plain-text and
    small-web editing with optional device-to-device vault sync.
  - `mere`: update pre-split copy so Mere is described as the five-crate
    linked-data and graph projection layer while the caption accurately notes
    the historical Graphshell capture from when Graphshell lived in the Mere
    workspace.
  - Review `turnstone`, `woodshed`, `cleromancy`, and `isocosm` copy for plain,
    experimental hobbyist tone without em-dashes or `"no X, no Y"` phrasing.
- Update `src/pages/home.rs`:
  - Adjust `METADATA` and `hero()` so the opening explicitly frames the stack
    as an experimental, open-source hobbyist workshop born from wanting a
    different kind of web browser and following the technical commitments that
    grew out of it, replacing grander pitch language (`"a platform to empower
    people"`, `"let a thousand communities bloom"`, or slogan-heavy framing)
    with plain, direct words.

### 5. Reduced GitHub metadata refresh (`content/github-metadata.json`)

- Run `./scripts/refresh-public-metadata.ps1` with authenticated `gh` after the
  authority edits validate, refreshing `content/github-metadata.json` from 17
  stale records (`2026-09-24`) to all 33 live public `merely-made` repositories
  with editorial IDs matching `content/repositories.toml` and up to 12 recent
  public events.

## Done-conditions

1. `python3 scripts/verify-viewer.py` passes unchanged viewer digests and gzip
   ceilings.
2. `cargo run --bin authority -- validate` and
   `cargo run --bin authority -- validate-metadata` pass with 33 curated public
   repositories and matching metadata records.
3. Using the workspace's stable per-checkout `CARGO_TARGET_DIR` for `merelyllc.com`:
   - `cargo fmt --all -- --check` (and on `crates/repo-graph` and
     `crates/radio-mirror`) passes.
   - `cargo clippy --all-targets` passes across root, `crates/repo-graph`, and
     `crates/radio-mirror`.
   - `cargo test` passes across root, `crates/repo-graph`, and
     `crates/radio-mirror`, including the `200 KiB` M3 baseline budget, the
     `320 KiB` raw `/repos/` budget, the `64 KiB` gzip `/repos/` first-load
     budget, the `128 KiB` gzip history budget, the 7-card showcase and Mere
     `ProjectionProof` checks, and the 41-URL canonical discovery set.
4. Exact Pages artifact checks pass on `.tmp/pages-artifact`:
   - `cargo run --bin site -- --output .tmp/pages-artifact`
   - `cargo run --bin authority -- validate-artifact . .tmp/pages-artifact`
   - `cargo run --manifest-path crates/repo-graph/Cargo.toml --bin projection-receipt -- .tmp/pages-artifact`
   - `MER3LY_SITE_DIR=.tmp/pages-artifact npm run smoke` passes if a Playwright
     Chromium browser is available locally (if absent locally, report it in Look
     Back and verify the triggered `pages.yml` workflow run on GitHub).
5. `.tmp/` output is removed after validation; touched TOML and Rust prose
   contains zero em-dashes and zero `"no X, no Y"` constructions; all pre-commit,
   post-commit, and pre-push `house` hooks pass without `--no-verify` and with
   zero AI self-attribution; `main` is pushed and clean.

## Stop rules

- Stop and ask Mark if adding relationship edges approaches or exceeds the
  `320 KiB` raw or `64 KiB` gzip `/repos/` delivery budgets rather than raising
  budget constants unilaterally.
- Do not add private repositories (`soothsayer`), external non-`merely-made`
  GitHub URLs in rendered prose, or unverified conceptual edges absent from
  manifests and README contracts.
