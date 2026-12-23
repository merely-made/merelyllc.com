# Mer3ly (`merelyllc.com`)

Source for the experimental project site at [merelyllc.com](https://merelyllc.com/):
a static Rust generator (Cambium views serialized to HTML) paired with optional
WebAssembly and WebGPU clients for the repository graph and radio device
previews, deployed to GitHub Pages. Every page remains readable as plain static
HTML when JavaScript, WebAssembly, or WebGPU is unavailable.

## What lives here

| Path | Role |
| --- | --- |
| `Cargo.toml` (`mer3ly-site`) | Static site generator (`site`) and artifact/content validator (`authority`) |
| `crates/repo-graph` (`mer3ly-repo-graph`) | Browser Graphshell viewer client for `/repos/`, loaded on interaction |
| `crates/radio-mirror` (`mer3ly-radio-mirror`) | Browser realization of Retinue's `radio-face` for the V4 bench and message-path lab |
| `content/*.toml` | Editorial authority for repository roles, relations, showcases, specs, and the open radio device catalog |
| `content/retinue-traces/` | Generated `retinue-sim` route traces and `provenance.toml` hashes checked by `authority` |
| `docs/` | Dated site and delivery plans |

## Status

Active personal company and project-map site. `pages.yml` builds, validates,
runs a Playwright smoke check, and publishes to GitHub Pages.

- Serves the home page, `/repos/` (static semantic index, matrix, and history
  frozen at build time, with the interactive Graphshell viewer loaded on first
  interaction), project profiles, the community-radio page, and the radio
  device catalog.
- `authority` validates `content/*.toml`, the GitHub metadata cache, and the
  final Pages output (file inventory, structured data, and absence of secrets
  or personal data).
- The site links only MPL-2.0 crates (`radio-mirror` and `radio-face`, plus
  pre-generated `retinue-sim` traces) and carries zero Reticulum-licensed
  dependencies.

## Build and check

```powershell
cargo run --bin site                          # generate the static site
cargo run --bin authority -- validate         # validate content manifests and trace hashes
.\scripts\refresh-public-metadata.ps1         # refresh cached public GitHub metadata
.\scripts\build-repo-graph.ps1                # rebuild the Wasm repository-graph client
.\scripts\build-radio-mirror.ps1              # rebuild the Wasm radio-mirror client
```

Run tests and browser smoke checks locally:

```powershell
cargo test
npm ci --ignore-scripts
npx playwright install chromium
npm run smoke
```

Set `$env:MER3LY_BROWSER_CHANNEL = "msedge"` on Windows to run the smoke check
against installed Edge instead of bundled Chromium. `authority -- validate-artifact . <artifact-root>`
checks an assembled Pages directory. Enable commit hooks with `prek install`
and run `prek run --all-files`; resolved dependency sets are recorded in git
notes (`house resolved show <commit>`).

## License

Source code is MPL-2.0 ([`LICENSE`](LICENSE)). Original prose and site artwork
are CC BY 4.0; imported project screenshots and Retinue trace provenance follow
[`CONTENT_LICENSE.md`](CONTENT_LICENSE.md).

---

*This readme is periodically refreshed with an automated workflow. I edit as needed but take it with a grain of salt!*
