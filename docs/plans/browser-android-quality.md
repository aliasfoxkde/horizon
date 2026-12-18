# Browser, Android and quality plan

Status (2026-12-14): the native tree is green; the wasm client, render crate
tests and game binary compile; the browser cdylib starts, creates a winit
canvas and runs the no-resources event loop. Nothing renders yet: headless and
headed Chrome in this environment never resolve
`navigator.gpu.requestAdapter()` (SwiftShader, Vulkan and the real AMD GPU all
time out), so the async renderer future stays pending. WebGL was tried and
hangs the page synchronously, so the source stays on the WebGPU backend.
`main` mirrors `horizon-rust/horizon`; `stable` is the fork's default branch and
holds all work.

## Phase 0 - repository workflow

- `main` fast-forwards from upstream only (`git pull --ff-only`), never commits.
- `stable` merges `main` at phase boundaries and is the fork default.
- Feature branches: `feature/web-runtime`, `feature/android-apk`, `feature/site`.
- Upstreamable fixes go on a topic branch from `main` and are PR'd upstream, then
  cherry-picked into `stable`.
- Acceptance: `git rev-list --left-right --count main...origin/main` is `0 0`.

## Phase 1 - browser runtime (horizon-game-web)

The entry is a wasm-bindgen cdylib (`crates/horizon-game-web`) with `webgpu`
enabled on wasm. Work is compile-driven and single-threaded.

- [x] wasm clock unified on `web_time`; std's wasm clock panics.
- [x] mimalloc, arboard, fs4, mio, socket2, cap-std and Vulkan HAL gated or
      shimmed for `wasm32-unknown-unknown`.
- [x] native-only mod runtime (wasmtime, native render, holder) excluded from
      the wasm graph.
- [x] inline thread handles in `horizon-guest-stack`.
- [ ] winit web runner: reach `EventLoop::new()` and create a canvas/window.
- [ ] wgpu WebGPU adapter + surface + first clear frame.
- [ ] resource import (`<input type=file webkitdirectory>` / OPFS) and a
      virtual filesystem in `horizon-platform`.
- [ ] singleplayer world load, input, save.
- Acceptance: Chrome 155 shows the title screen, loads a world and saves it.

## Phase 2 - web deployment

- `site/index.html` landing page at `https://aliasfoxkde.github.io/horizon/`.
- `site/app/` wasm app at `https://aliasfoxkde.github.io/horizon/app/`.
- Enable project Pages on `aliasfoxkde/horizon`, deploy with
  `actions/upload-pages-artifact` + `actions/deploy-pages` from `stable`.
- Generated `site/app/pkg/` is gitignored; hashed wasm names for caching.
- No Mojang files are hosted. The Minecraft APK is not redistributed: link to
  the official download only.
- Acceptance: both URLs return 200 and the app boots from the subpath.

## Phase 3 - Android

- Toolchain: SDK cmdline-tools, NDK r27+, JDK, Gradle, `cargo-ndk`, targets
  `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`.
- `android/` Gradle project with a `NativeActivity`, `minSdk 26`,
  `targetSdk 35`, ABI splits, icons from `packaging/icons`.
- Rust: `cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release
  -p horizon-client --no-default-features` then `./gradlew assembleRelease`.
- Runtime: touch controls, mobile UI scale, back button, lifecycle, SAF
  resource/save import.
- Signing: keystore from CI secrets; version from build info.
- Acceptance: signed APK installs and plays on a device; artifact in CI.

## Phase 4 - quality and release

- Aegis scan of every changed file; findings fixed or baselined with a reason.
- `python3 tools/pr_ready.py`: fmt, clippy `-D warnings`, touched-crate tests.
- Coverage: `cargo llvm-cov`; raise to 99% for changed code, then document gaps.
- Actions checked locally with GitForge/act before pushing.
- Docs updated for every user-visible change; `docs/README.md` index kept.
- Release: changelog, GitHub release with desktop artifacts, Pages deploy.

## Known blockers

1. No WebGPU adapter can be obtained in this environment, so the first frame
   cannot be validated here. The browser also still needs a real platform
   filesystem and a cooperative task model; inline threads are only a
   compile-time bridge.
2. Android cannot be built in this environment until the SDK/NDK/JDK exist.
3. Minecraft's APK must not be hosted; the landing page links to Mojang.
4. The shared checkout is used by other agents; long builds can be delayed by
   host admission and the branch may change underneath.

## Architecture decisions (browser runtime)

### Clock
`std::time::Instant`/`SystemTime` panic on `wasm32-unknown-unknown`
(`library/std/src/sys/time/unsupported.rs`). The client uses one `web_time`
clock (`web_time` re-exports `std` off wasm, so native types stay identical).
Every crate in the browser graph must import that clock, not `std::time`.
Files in the graph: `horizon-client`, `horizon-client-render`, `-input`,
`-gameplay`, `-cosmetics`. Adding a new client crate means checking its
`Instant`/`SystemTime` imports.

### Threads
`wasm32-unknown-unknown` has no threads (no shared memory, no `SharedArrayBuffer`
on GitHub Pages, which cannot send COOP/COEP). `std::thread::spawn` compiles and
panics at run time. `horizon-guest-stack::builder()` therefore runs work inline
on wasm (`Handle`/`ScopedHandle`), which is a compile bridge, not a scheduler.
Sites that block forever (server loops, watchers, submit threads) must become
cooperative tasks or be disabled. The submit queue already has a wasm path that
submits in place; the pack loader and shader-stack jobs run inline.

### Async WebGPU initialization
`Instance::request_adapter`, `Adapter::request_device` and wgpu error-scope
pops are browser promises. Blocking on them via `pollster` hits the no-threads
condvar panic. The current design:
- `loading_renderer_async` awaits `Renderer::new`.
- `no_resources` spawns it with `wasm_bindgen_futures::spawn_local` and stores
  the result in `Rc<RefCell<Option<Renderer>>>`.
- Synchronous wgpu error-scope waits are skipped on wasm.
Remaining work: the same spawn-and-store pattern for the loading screen and
main menu, then a redraw when the renderer lands.

### Filesystem and resources
The browser cannot read the desktop filesystem. Needed:
- A virtual filesystem in `horizon-platform`: OPFS for game files and saves,
  `<input type=file webkitdirectory>` for importing prepared resources.
- Resource preparation needs Java 25 on desktop. The browser must import an
  already-prepared folder (or wait for the "prepare without Java" work).
- `horizon-assets::zip` is native-only; browser packs read bytes through the
  virtual FS and need a wasm archive path.

### Mod runtime
`wasmtime` cannot run inside wasm. The browser build loads no code mods
(`CodeRuntime` is empty, no code packages). Data/resource packs remain possible.
Wasm mods in the browser need a different design (for example a JS/Worker
component runtime), which is out of scope until the client renders.

## Phase detail and task IDs

### A. Browser first frame
- A1 (done) canvas and event loop. A2 async renderer bootstrap (done for the
  no-resources screen). A3 obtain a WebGPU adapter in a test browser (blocked
  here). A4 surface configuration and first clear. A5 loading-screen and menu
  renderer handoff. A6 remove the temporary console milestone logs.
- Acceptance: a screenshot of a drawn loading screen in a browser with WebGPU.

### B. Browser resources and saves
- B1 OPFS virtual FS. B2 directory import. B3 zip/archive reads on wasm.
  B4 options and saves. B5 singleplayer world load and save.
- Acceptance: import a prepared 26.3 folder, open a world, save, reload.

### C. Web deployment
- C1 Pages workflow (written). C2 deploy `/horizon` (done). C3 deploy
  `/horizon/app` after A. C4 verify both URLs.
- Acceptance: both URLs return 200 and the app renders.

### D. Android
- D1 (done) toolchain under `~/Android`: JDK 21, SDK 35, build-tools 35,
  NDK 27.2, Gradle 8.10.2, cargo-ndk.
- D2 (done) Gradle NativeActivity project in `android/`; `horizon-game` is a
  cdylib; `android-apk.yml` builds both ABIs and uploads APKs.
- D3 (partial) debug APK builds for arm64-v8a and x86_64; signed release APK
  assembles and verifies with apksigner. It has not booted: the emulator hangs
  in gfxstream/Vulkan init on every graphics mode, so a real device is needed.
- D4 touch controls and mobile UI. D5 SAF import. D6 optimized release libs in
  CI and a published APK.
- Acceptance: signed APK plays on a device.

### E. Quality and release
- E1 Aegis triage (new code clean; false positives documented).
- E2 wasm warning cleanup: 72 warnings, mostly native-only dead code; gate
  items with `#[cfg(not(target_arch = "wasm32"))]` instead of allows.
- E3 native clippy: blocked by `libudev.pc`; needs `libudev-dev` or a local
  synthetic pkg-config file.
- E4 fmt (swept crates done; whole tree still has drift).
- E5 coverage report for changed crates, then a baseline.
- E6 GitForge gate green; E7 release and Pages deploy.

## CI/CD best practices to apply
- Pin third-party actions to commit SHAs; keep first-party (`actions/*`) on a
  major version.
- Least-privilege `permissions:` per workflow; `pages: write`/`id-token: write`
  only on the deploy job.
- One `concurrency` group per deployable workflow with `cancel-in-progress`.
- Cache Rust builds (`Swatinem/rust-cache`) and the wasm-bindgen CLI.
- Separate build and deploy jobs; deploy takes the artifact, never rebuilds.
- Keep the wasm artifact out of git; ignore `site/app/pkg/`.
- Fail fast with `-D warnings` only after the warning debt is cleared.

## Risk register
| Risk | Impact | Mitigation |
|---|---|---|
| No WebGPU adapter in the test environment | first frame unverifiable | test on the user's Chrome; keep WebGPU backend |
| Thread model is cooperative-less | hangs when a loop runs inline | port long-lived loops to tasks or disable them |
| Java-dependent resource prep | browser can't prepare assets | import desktop-prepared folder |
| Shared worktree with other agents | concurrent branch changes, locks | commit via `stable` in a separate worktree |
| 393 MB debug wasm | slow load, too big for Pages | release build + wasm-opt, hashed names |
| Android SDK absent | no APK | install to `$HOME/Android` (no root) |

## Status matrix (2026-12-14)

| Track | Item | State | Evidence |
|---|---|---|---|
| Browser | wasm client check | done | `cargo check -p horizon-client --target wasm32-unknown-unknown --no-default-features` exit 0 |
| Browser | wasm game check | done | `cargo check -p horizon-game --target wasm32-unknown-unknown --no-default-features` exit 0 |
| Browser | canvas + event loop | done | Chrome: `canvas 1`, `no_resources: resumed` |
| Browser | first rendered frame | blocked | no WebGPU adapter: `requestAdapter()` times out on SwiftShader, lavapipe, AMD GPU |
| Browser | resource import / saves | blocked | needs the browser filesystem and a renderer |
| Web | landing page | done | https://aliasfoxkde.github.io/horizon/ returns 200 |
| Web | app deployment | partial | `pages.yml` builds and deploys `site` via Actions (actionlint clean, `act -l` shows build/deploy); the app page renders nothing yet |
| Android | toolchain | done | `~/Android`: JDK 21, SDK 35, NDK 27.2, Gradle 8.10.2, cargo-ndk |
| Android | APK project | done | `android/`, NativeActivity; debug APK for arm64-v8a and x86_64 |
| Android | signed release APK | done | `assembleRelease`; `apksigner verify` → CN=Horizon |
| Android | CI workflow | done | `android-apk.yml`: actionlint clean, `act -n` job succeeded |
| Android | boot / touch UI | blocked | emulator hangs in gfxstream/Vulkan init; no device attached |
| Quality | Aegis audit | partial | full scan run: 334 critical, 5,482 high, 96,244 medium, 157,848 low, 10,418 info; new-code findings fixed |
| Quality | focused tests | partial | `cargo check -p horizon-client-render --no-default-features --tests` exit 0 |
| Quality | shaders coverage | partial | 94.19% lines (`cargo llvm-cov -- --include-ignored`); `biomes`, `array_constructors`, `lang`, `sky_visibility` at 100% |
| Quality | render tests | partial | 758 passed with `WGPU_BACKEND=gl`; Vulkan adapter enumeration hangs in this environment, and 16 GPU-context tests stall on every backend |
| Quality | client tests | done | `cargo test -p horizon-client --lib --tests` (no incremental, debuginfo off): 2361 lib + 16 integration passed, 0 failed, 4295 ignored |
| Quality | crate batch tests | done | 18 CPU-only crates (assets, world, protocol, command, items, gameplay, chat-filter, java-properties, chunk-codec, chunk-store, addresses, simd, theme, client-input, cosmetics, name-tag, narrator, perf-format): 2447 passed, 0 failed, 281 ignored |
| Quality | crate batch tests 2 | done | 21 crates (client-core, hooks, internals, mod-api, mod-api-macros, mod-deps, mod-package, mod-points, mod-source, mod-surface, mod-vocab, optifine, platform, polytone, port-pack, server-files, system, threads, game-discovery, official-servers, hdr): 1762 passed, 0 failed, 29 ignored |
| Quality | crate batch tests 3 | done | 16 crates: 744 passed, 0 failed, 102 ignored; horizon-discord 7 passed after fixing a bad `crate::Instant` import; horizon-mod-host and horizon-mod-dimension-game blocked by the missing `libudev-dev` |
| Quality | crate batch tests 4 | done | relay, perf, perf-share, port-pack-cli, cargo-horizon-mod, web-support, mod-api-gen-tests, modding-examples, server-launch: 139 passed, 0 failed, 6 ignored |
| Quality | launcher tests | blocked | `launcher/` and `horizon-mod-host` fail in `libudev-sys` without `libudev-dev` |
| Quality | actionlint | partial | `android-apk.yml` and `pages.yml` clean; the 36 upstream workflows keep pre-existing findings (custom runner labels, shellcheck hints, GitHub features newer than actionlint) |
| Quality | strict workspace clippy | partial | `-D warnings` passes on 5 main crates and 4 crate batches (69 crates); `horizon-game`, `horizon-mod-host`, `horizon-mod-dimension-game` and `launcher/` blocked by missing `libudev-dev` |
| Quality | GitForge gate | partial | `gitforge check --fast --changed` ran, surfaced fmt/clippy issues (fixed), then timed out |
| Release | GitHub release | not applicable yet | no booted APK and no rendered web app to publish |

## What unblocks what

1. A Chrome with a working WebGPU adapter unblocks: first frame → Pages app
   deployment → resource import → world saves.
2. A bootable Android target (real device or a working emulator) unblocks: APK
   boot → touch UI → a published Android release.
3. `libudev-dev` (or a synthetic pkg-config entry) unblocks strict native
   clippy; the long workspace builds then need time, not code.

## Honest assessment

The compile and packaging tracks are in good shape: the browser graph
compiles, the game binary compiles for wasm, the APK builds and signs for two
ABIs, and the deployed landing page is live. The runtime tracks are not
verifiable in this environment, and the quality objective (99% coverage,
strictest lints) is a long program, not a session: the repository is millions
of lines with a large pre-existing warning and pattern-scan backlog.
