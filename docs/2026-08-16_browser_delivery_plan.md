# Browser delivery

**Status (2026-12-13):** Woodshed runs in a browser at mer3ly.net from its own
codebase; see "Woodshed in a browser" below. As of 2026-10-09, shared Rust
behavior drives the deployed devices,
message-path lab and projection proof. Their site presentation remains
lightweight. The repository page now opens through the shared frozen scene,
matrix and history readers, loading the existing sandbox on first interaction.
The Graphshell viewer cutover remains open; Ruling 157 sets its delivery caps.
See the current
[site canvas plan](2026-09-30_graphshell_site_canvas_plan.md). The original
architecture assessment below records the 2026-08-16 source.

Mere's design-language continuation is the shared cross-app context:
`mere/design_docs/2026-08-23_projection_scenes_and_graph_native_platform.md` §9.
Its app composition brief distinguishes retained Cambium sessions, owner-served
projections and the separate Moot Wasm applet experiment. Browser-local sessions,
extensions and attached native Turnstone sessions retain their own capability,
storage and carrier gates; static site delivery does not settle those choices.

## Purpose

Ship the Merely applications as real applications in a browser, not as
reimplementations of their views. Cross-platform including the web is a product
thesis, not a demo: the browser is the cheapest way to distribute the apps and
the fastest loop for refining them.

At this plan's original assessment, the site embedded Rust as computation only:
`crates/repo-graph` was 936 KB and the drawing happened in
`assets/graph-sandbox.js`. Three deployed surfaces now consume shared Rust
behavior, including firmware screens and the projection replay session. The
sandbox and viewer mount remain the application-delivery target.

## The load-bearing finding

The work belongs in Cambium, not in each application.

Six of seven candidate applications already consume Cambium: turnstone,
isometry, hocket, cleromancy, mesocosm, woodshed. Only paredros does not. An
application that gains a browser target on its own gains it once; Cambium
gaining a browser host gives it to all six.

The precedent is Woodshed's. It donated `cambium-genet-winit-host` on
2026-08-09 and became its first consumer; its binary fell from 1728 to 211
lines of host code. The same move applies here with a different donor.

## Architecture

An earlier draft of this plan named `graphshell-web` as the donor. Reading the
code falsified that. Its chrome is stateless: `build_chrome_scene` constructs a
fresh `ScriptedDom` and a fresh `GenetAppRunner` on every call, lays out, emits
a paint list and returns a Scene. Its event wiring routes into the content
layer, Mere's `Canvas`, and the chrome receives no pointer or keyboard input at
all. So it holds no retained layout, no hit testing, no input routing into
Cambium and no accessibility. What it can donate is `web_gpu.rs`, 108 lines that
already delegate to `genet-render-host`, plus a `requestAnimationFrame` loop.

The donor is `cambium-genet-winit-host` itself. It carried 3544 lines and only
64 winit references, so the machinery was already close to windowing-neutral;
it had simply never been asked to prove it.

Target shape, siblings under `genet/components/cambium/`:

| Crate | Role |
|---|---|
| `cambium-genet-host` | the neutral machinery: input vocabulary, routing, layout, paint, accessibility |
| `cambium-genet-winit-host` | winit event source over it |
| `cambium-genet-web-host` | DOM event source over it |

Cambium already survives the browser. It is in `graphshell-web`'s
`wasm32-unknown-unknown` graph today, with `meristem`, `sprigging`,
`genet-layout` and `genet-render-host` beside it.

### Three seams, not one

| Seam | Winit side | Browser side |
|---|---|---|
| Input | `winit::keyboard` | DOM events |
| Surface | `genet_winit_host::SurfaceHost` | `genet_render_host::{RenderCore, WindowSurface}` |
| Accessibility | `cambium-winit-a11y`, an AccessKit tree attached to a window handle | a DOM and ARIA tree, not yet built |

The third is not a port, and this plan's first draft was wrong about why. It
said a browser's accessibility is the document already on screen, so the DOM
discharges the duty AccessKit discharges on the desktop. That holds for an
ordinary web page. It does not hold here: Cambium presents through netrender
onto a `<canvas>`, and a canvas has no accessible structure. To a screen reader
it is one opaque graphic, whatever is painted on it.

So the browser needs exactly what the desktop needs, a parallel tree projected
from the layout and kept in step with it. Only the material differs, DOM
elements with ARIA rather than AccessKit nodes. That is a real projection to
build, comparable in size to `cambium-winit-a11y`'s, and it is the largest
piece of work this plan has that is not yet done.

The seam itself is small and is settled: `A11yHost::new`, one `sync` returning
requests, and a drain. The crux was `sync`'s `window` parameter, since a
browser has no handle to attach to; the neutral signature drops it and each
event source holds its own. The host's own accessibility machinery is neutral
and already runs in a browser, focus tracking and the routing that turns a
reader's Click or Focus into the same paths a pointer takes. What is missing is
only the projection that would let a reader perceive the tree at all.

`cambium-genet-web-host` therefore ships a documented gap rather than a
plausible stub: a role and label on the canvas, and no projected tree. A
partial projection would sound like a working interface while being
confidently wrong, and would stop the gap being visible to whoever decides
what to fix next.

### Landed so far

The split is done and the browser source exists.

`cambium-rootstock` holds the host: lifecycle, state, hooks, the
application-facing context, retained layout, input routing, focus and spatial
navigation, frame pacing, and the accessibility contract. It compiles for
`wasm32-unknown-unknown`, which is the first evidence for this plan rather than
an argument for it.

`cambium-genet-winit-host` is now one event source over it, holding the event
loop, the winit conversions, the client-side window frame, and the headless
harness. `cambium-genet-web-host` is the second: a canvas surface, the five
window answers a tab can honestly give, DOM event conversion, a frame loop, and
`mount`, which puts an application on a canvas the way `run` puts one in a
window.

Four seams cross the boundary, each drawn by what a browser can answer
honestly: input, accessibility, surface, and window. Nothing in the
application-facing API names a windowing system, which is why woodshed's own
code stopped importing `winit::keyboard` along the way.

Open: the ARIA projection above.

### Woodshed in a browser (2026-12-13)

[Run Woodshed](https://mer3ly.net/woodshed/). The release named in
`mer3ly.net/apps.toml` at review is `woodshed-20261212-4bbdd603c`.
That includes sound. It predates the Related note clock in Woodshed
`4dd51c7f`. Updating either site's pages does not update the app bundle.

The company site's carousel uses the Stage image credited in
`content/showcases.toml`. Its theme switch and `assets/graph-panel.js`
control the site and repository map, not the embedded practice surface.
Changes shared with desktop belong in Woodshed's Rust views. The historical
Chrome observations below apply to the builds they describe.

Woodshed runs at `mer3ly.net/woodshed/`. `woodshed-web` mounts the
product root `stage_root` over a fresh `UiState`, the same view and state the
desktop draws, through `cambium-genet-web-host`. Woodshed commit f726710c moved
what both hosts need out of the desktop crate into `woodshed-views`: the
custom-paint leaf sync, the bundled faces, the focused-text seam and the key
policy. Verified in Chrome: the stage, fretboard, Related panel and Set graph
render; picking a scale, staging it into the Set and typing in catalog search
all work.

The browser binds the CSS generics (`sans-serif`, `system-ui`, `monospace`,
`serif`) to bundled faces, because a tab has no system fonts and the host
installs no fallback. IBM Plex Sans was added for that. Symbol glyphs the
desktop takes from system fonts (the play triangles on Hear catalog and Run)
still draw as missing-glyph boxes.

Payload: 23.6 MB raw, 9.0 MB gzipped, `web-release` profile with wasm-opt.
The profile optimizes for speed (7.7 MB gzipped at `opt-level = "s"`) because
sound renders on the page's own thread. That is more than twice the 3.8 MB measured on `graphshell-web` and strengthens
the case for Livery below.

Delivery is `merely-made/mer3ly.net`: each app is built in its own repository
(`scripts/build-web.sh` in woodshed), attached to a release of mer3ly.net as
one archive tagged with the source commit, and named in `apps.toml`. The Pages
workflow compiles nothing; it downloads the named releases. Wasm stays out of
git history, as the Operating costs below require. merelyllc.com stays the
editorial site; mer3ly.net is where the apps run.

Sound landed on 2026-12-12 (Woodshed commit 4bbdd603): the desktop's audio
backend moved into `woodshed-playback`, and CPAL carries the same graph to Web
Audio. Measured in Chrome: the metronome, catalog and Card previews, Rehearsal
and the Looper's backing produce signal. A long repaint can still cause a short
hiccup. Woodshed's host and platform plan records the details.

Not in the browser yet, each behind an existing seam: the microphone (tuner,
recording, calibration), MIDI (Web MIDI behind the MIDI seam) and saving
(muniment's IndexedDB backend behind the session store, with the persona
vault). Until then every visit starts fresh.

## Payload, and the lever that moves it

Measured on `graphshell-web`, `wasm32-unknown-unknown`:

| Build | Raw | Gzipped |
|---|---|---|
| Debug artifact committed 2026-08-06 | 104 MB | |
| Release, default profile | 21.4 MB | |
| Release, size profile (`opt-level="s"`, thin LTO, `strip="symbols"`, `codegen-units=1`) | 12.7 MB | 3.8 MB |
| `repo-graph`, for comparison | 936 KB | 333 KB |

The size profile costs 19m 29s to build. It is a local cost: the site commits
artifacts rather than building them in the Pages workflow.

The graph holds 399 distinct crates, fourteen of which are Servo or Stylo:
`genet-stylo`, `genet-stylo-atoms`, `genet-stylo-dom`, `genet-stylo-static-prefs`,
`genet-stylo-traits`, `servo-base`, `servo-config`, `servo-config-macro`,
`servo-malloc-size-of`, `servo-pixels`, `servo-url`, `stylo_derive`,
`stylo_malloc_size_of`, `stylo_taffy`. A full CSS engine is riding along.

An application that is not the whole web does not need it. Livery is the exit
and it is further along than the browser question has noticed: an 87-property
Cambium lane catalog generating a typed `ComputedValues`, a resolver covering
declaration and shorthand parsing, selector matching, cascade ordering,
inheritance and media evaluation, with the Cambium integration in `genet-livery`
carrying a `LayoutDom` adapter, a concrete style plane and a standalone Taffy
box path with neutral paint emission. Its own manifest names no Stylo.

Livery states the split this plan needs: the first lane is Cambium structural
UI, and fullweb documents continue on Genet Stylo. Applications sit on the
first lane. Livery is therefore the payload lever, and the browser is the
strongest argument yet for finishing it.

Until Livery drives Cambium's views, every browser application carries the
Servo CSS engine. That is the difference between a 3.8 MB download and
something plausibly under a megabyte.

## Collaboration

Joining someone's document must be possible.

iroh compiles to `wasm32-unknown-unknown` with wasm-bindgen. Browsers cannot
send UDP from inside the sandbox, so every browser connection is relayed. The
relay cannot decrypt what it carries; connections stay end to end encrypted.

Two facts about the present state:

- `graphshell-web`'s wasm graph contains no networking at all. Not iroh, not
  p2panda, not quinn. Collaboration is additive work, not a port.
- `murm/transport` describes itself as the transport "for the Mere browser" and
  is iroh over QUIC. It is native in practice.

GitHub Pages is static, so the relay lives somewhere else. `iroh-relay` is a
single binary wanting a public IP, a DNS name and TCP 80/443, with ACME TLS
built in. One relay carries up to 60,000 concurrent connections; two in
separate regions is the production shape, and clients fall back between them
automatically.

### People as their own relay

The relay being a plain binary makes owner-run relays a first-class option
rather than a workaround. A person who wants their collaboration to touch
nothing of ours points their peers at their own relay. This matches the
sovereignty posture the rest of the stack already takes, and it moves the
infrastructure cost off Merely for the people who care most about it.

Merely still runs relays, because a default that requires standing up a server
is not a default.

## Memory64 posture

Deferred, and not for toolchain reasons.

| | |
|---|---|
| `wasm64-unknown-unknown` | Tier 3; no prebuilt std, needs `build-std` on nightly |
| `panic = "unwind"` | unsupported on the target |
| wasm-bindgen | supports it; `usize` and pointers lowered through an f64 JS ABI |
| Chrome / Firefox | 133+ / 134+ |
| Safari / WebKit | unsupported, every version through 26.5-TP |
| Global reach | 72.08% |

WebKit has shipped nothing in roughly eighteen months since Chrome. So mem32 is
not a fallback that retires when Safari catches up; it is a co-primary, and it
is the one covering every iPhone. This is the framing the Vano work already
uses: Boa is the durable primary for WebKit and iOS, not a fallback, because
Nova's `Value` is word-size asserted.

The concrete thing mem64 buys in this stack is Nova instead of Boa. That driver
is not live here: `graphshell-web`'s wasm graph contains no JavaScript engine at
all. Whether wgpu, genet, netrender and Stylo build for wasm64 is unmeasured,
and measuring it needs nightly and `build-std`.

Revisit when a JavaScript engine lands in a browser application, or when an
application demonstrably wants more than 4 GB.

## Original application order (August 2026)

Ranked by what each one teaches, with the owner's assessment recorded:

1. **Woodshed:** delivered with playback. See the December findings above.
2. **Hocket:** uses the same native `audio-runtime` but has its own engine
   and capture policy. The shared DSP library does not supply a browser
   device. Browser input, clock behavior and project round trips remain open.

3. **cleromancy**, admissible once its design is settled.
4. **isometry**, conditional on whether people can join instances. That is the
   same relay question as collaboration, so it follows that work rather than
   leading it.
5. **turnstone**. Not the hardest once it is not carrying the whole web; like
   the rest it is GUI work and refinement.
6. **mesocosm** and **paredros**: not settled, not beyond prototype. Out of
   scope until they are.

**Audio boundary, December 2026.** CPAL itself supplies Web Audio output
in Woodshed. Its `woodshed-playback` backend is shared by its two hosts,
not by every application. Redshank's browser target mounts the desktop
views over fixture state, without decoding or advancing playback.
Wavicle's Wasm-compatible codec does not supply any of those host services.
Ringdown's MIDI and instrument support is desktop work.

## Costs

### Engineering

- Extract the Cambium web host from `graphshell-web`'s GPU and event halves.
  Paid once; six applications collect it.
- A `web` feature cone and a presenter crate per application. Small per
  application, and the shape is already proven twice.
- Browser audio input, device policy and durable media storage per host.
  Shared signal processing alone does not cover these.
- Browser transport: iroh over wasm, plus whatever session and presence model
  joining implies. The largest single item, and the one with no existing proof
  in this stack.
- Livery far enough to drive Cambium views without Stylo. Already in flight and
  independently motivated; the browser makes it urgent rather than merely
  desirable.

### Payload

The original 3.8 MB gzipped figure was for Graphshell, not a per-app size.
Woodshed measured 9.0 MB gzipped with the speed profile above.
Plausibly under a megabyte once Livery displaces it, unmeasured until it does.

### Infrastructure

- Two `iroh-relay` instances in separate regions is the production shape. Each
  is a small public Linux host with ports 80 and 443 open. Commodity pricing;
  the recurring cost is per month and per region, not per user, until 60,000
  concurrent connections per relay is in sight.
- Owner-run relays cost Merely nothing and cost the owner a host.
- Cloudflare is usable, but not for `iroh-relay` as shipped: Workers and
  Durable Objects would mean writing a relay rather than running the one that
  exists. Worth pricing only if the commodity host proves wrong.

### Operating

- 19m 29s per size-profiled application build, locally.
- Artifacts ship as release assets rather than committed files. Pushing the
  init and then releasing keeps the site repository from absorbing 12.7 MB per
  rebuild, which at the current cadence would pass 1 GB inside a hundred
  rebuilds.
- Two artifacts per application if mem64 is ever taken, which is one of several
  reasons it is deferred.

## Done conditions

- A named Cambium web host exists as a sibling to `cambium-genet-winit-host`,
  and `graphshell-web` consumes it rather than hand-rolling its own.
- A second application runs in a browser through that host, with its native
  build unchanged.
- The browser build of at least one application resolves and lays out without
  Stylo in its dependency graph.
- Two people, in two browsers, on two machines, edit one thing and both see it.
- A person can point that collaboration at a relay they run.
- Each shipped application has a static readable form that needs no JavaScript,
  WebAssembly or WebGPU, per the site's standing constraint.

## Open decisions

- Which repository owns the Cambium web host: genet beside the winit host is
  the obvious answer, and this plan assumes it.
- Whether Merely's default relays are Merely-run or a named third party.
- Whether isometry's joining model is peer-to-peer through the relay or an
  instance a host publishes.
