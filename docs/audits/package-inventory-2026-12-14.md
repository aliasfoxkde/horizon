# Cargo workspace package inventory

**Snapshot:** 2026-12-14, source checkout `7cf93c506a80498c484683b1d6bea56364500910`.
**Scope:** 83 Cargo packages in `cargo metadata --no-deps` workspace membership; 81 literal `workspace.members` entries; 34 tracked workflow files.

This is a navigation and coverage-planning index, not a test-coverage report. `[[test]]` target counts omit unit tests embedded in library/binary sources. A missing exact documentation or workflow mention can still be covered by grouped prose or a generic workspace-wide job. Generated code, fixtures, and runtime data need a separate ownership review.

| Package | Path | Manifest target kinds | Explicit test targets | Exact name/path in `docs/architecture.md` | Exact package/path reference in tracked workflows | Workspace membership |
| --- | --- | --- | ---: | --- | --- | --- |
| cargo-horizon-mod | crates/cargo-horizon-mod | bin, test | 7 | yes | cargo-horizon-mod.yml, ci.yml, game-build.yml, wasm-std-hosts.yml | yes |
| horizon-addresses | crates/horizon-addresses | lib | 0 | yes | launcher.yml | yes |
| horizon-anticheat | crates/horizon-anticheat | lib | 0 | yes | launcher.yml | yes |
| horizon-antidupe | crates/horizon-antidupe | lib | 0 | no exact mention | launcher.yml | yes |
| horizon-assets | crates/horizon-assets | example, lib | 0 | yes | launcher.yml | yes |
| horizon-bench | crates/horizon-bench | lib | 0 | yes | launcher.yml, perf-wasm.yml | yes |
| horizon-bots | crates/horizon-bots | bin | 0 | yes | no exact mention | yes |
| horizon-chat-filter | crates/horizon-chat-filter | lib, test | 1 | no exact mention | no exact mention | yes |
| horizon-chunk-codec | crates/horizon-chunk-codec | example, lib | 0 | no exact mention | no exact mention | yes |
| horizon-chunk-store | crates/horizon-chunk-store | lib | 0 | no exact mention | no exact mention | yes |
| horizon-client | crates/horizon-client | custom-build, lib, test | 1 | yes | ci.yml, crowdin.yml, game-build.yml, launcher.yml, parity-fuzz.yml | yes |
| horizon-client-core | crates/horizon-client-core | example, lib | 0 | yes | no exact mention | yes |
| horizon-client-gameplay | crates/horizon-client-gameplay | lib | 0 | yes | no exact mention | yes |
| horizon-client-input | crates/horizon-client-input | lib | 0 | yes | no exact mention | yes |
| horizon-client-lib | crates/horizon-client-lib | bin, custom-build, example, lib, test | 11 | yes | ci.yml, game-build.yml | yes |
| horizon-client-render | crates/horizon-client-render | example, lib, test | 7 | yes | game-build.yml, pack-bench.yml | yes |
| horizon-command | crates/horizon-command | lib | 0 | yes | no exact mention | yes |
| horizon-core | crates/horizon-core | bin, example, lib, test | 1 | yes | ci.yml, launcher.yml | yes |
| horizon-cosmetics | crates/horizon-cosmetics | example, lib | 0 | yes | launcher.yml | yes |
| horizon-discord | crates/horizon-discord | lib | 0 | no exact mention | no exact mention | auto-included |
| horizon-dualsense | crates/horizon-dualsense | example, lib | 0 | yes | no exact mention | yes |
| horizon-engine-slots | crates/horizon-engine-slots | lib | 0 | no exact mention | no exact mention | yes |
| horizon-friends | crates/horizon-friends | lib | 0 | yes | launcher.yml | yes |
| horizon-game | crates/horizon-game | bin, custom-build, lib, test | 1 | yes | ci.yml, game-build.yml, nightly.yml, parity.yml | yes |
| horizon-game-discovery | crates/horizon-game-discovery | bin, lib | 0 | no exact mention | launcher.yml | yes |
| horizon-game-web | crates/horizon-game-web | cdylib | 0 | no exact mention | no exact mention | yes |
| horizon-gameplay | crates/horizon-gameplay | lib | 0 | yes | no exact mention | yes |
| horizon-guest-stack | crates/horizon-guest-stack | lib | 0 | no exact mention | launcher.yml | yes |
| horizon-hdr | crates/horizon-hdr | lib | 0 | no exact mention | no exact mention | yes |
| horizon-heartbeat | crates/horizon-heartbeat | lib | 0 | yes | no exact mention | yes |
| horizon-hooks | crates/horizon-hooks | lib | 0 | yes | launcher.yml | yes |
| horizon-hot-paths-game | crates/horizon-hot-paths-game | bin | 0 | no exact mention | no exact mention | yes |
| horizon-internals | crates/horizon-internals | lib | 0 | no exact mention | no exact mention | yes |
| horizon-items | crates/horizon-items | example, lib | 0 | yes | no exact mention | yes |
| horizon-java-properties | crates/horizon-java-properties | lib, test | 1 | no exact mention | launcher.yml | yes |
| horizon-mcp | crates/horizon-mcp | lib | 0 | no exact mention | launcher.yml | yes |
| horizon-mod-api | crates/horizon-mod-api | custom-build, example, lib, test | 23 | no exact mention | ci.yml | yes |
| horizon-mod-api-gen | crates/horizon-mod-api-gen | bin, example, lib, test | 5 | no exact mention | ci.yml, launcher.yml, sdk-publish.yml | yes |
| horizon-mod-api-gen-tests | crates/horizon-mod-api-gen/dispatch-tests | custom-build, lib | 0 | no exact mention | no exact mention | yes |
| horizon-mod-api-macros | crates/horizon-mod-api-macros | proc-macro | 0 | no exact mention | launcher.yml | yes |
| horizon-mod-deps | crates/horizon-mod-deps | lib | 0 | no exact mention | no exact mention | yes |
| horizon-mod-dimension-game | crates/horizon-mod-dimension-game | bin, test | 1 | no exact mention | no exact mention | yes |
| horizon-mod-host | crates/horizon-mod-host | custom-build, example, lib | 0 | no exact mention | no exact mention | yes |
| horizon-mod-package | crates/horizon-mod-package | example, lib, test | 2 | no exact mention | launcher.yml, mod-registry.yml | yes |
| horizon-mod-points | crates/horizon-mod-points | lib | 0 | no exact mention | no exact mention | yes |
| horizon-mod-render | crates/horizon-mod-render | custom-build, lib | 0 | no exact mention | no exact mention | yes |
| horizon-mod-runtime | crates/horizon-mod-runtime | lib, test | 2 | no exact mention | launcher.yml | yes |
| horizon-mod-source | crates/horizon-mod-source | lib | 0 | no exact mention | launcher.yml | yes |
| horizon-mod-surface | crates/horizon-mod-surface | lib | 0 | no exact mention | launcher.yml | yes |
| horizon-mod-vocab | crates/horizon-mod-vocab | custom-build, lib, test | 3 | no exact mention | ci.yml, launcher.yml, sdk-publish.yml | yes |
| horizon-mod-wasm | crates/horizon-mod-wasm | custom-build, lib, test | 19 | no exact mention | ci.yml, wasm-std-hosts.yml | yes |
| horizon-mod-wasm-wire-loopback | crates/horizon-mod-wasm/wire-loopback | custom-build, test | 1 | no exact mention | no exact mention | yes |
| horizon-modding-examples | docs/modding/examples | custom-build, lib | 0 | yes | no exact mention | yes |
| horizon-name-tag | crates/horizon-name-tag | lib | 0 | no exact mention | no exact mention | yes |
| horizon-narrator | crates/horizon-narrator | example, lib | 0 | no exact mention | no exact mention | yes |
| horizon-official | crates/horizon-official | bin, custom-build, lib | 0 | yes | ci.yml, game-build.yml | yes |
| horizon-official-servers | crates/horizon-official-servers | lib | 0 | no exact mention | no exact mention | auto-included |
| horizon-optifine | crates/horizon-optifine | example, lib | 0 | yes | no exact mention | yes |
| horizon-perf | crates/horizon-perf | bin, rlib, test | 2 | no exact mention | perf-wasm.yml | yes |
| horizon-perf-format | crates/horizon-perf-format | custom-build, lib, test | 1 | yes | ci.yml, launcher.yml, perf-wasm.yml | yes |
| horizon-perf-share | crates/horizon-perf-share | lib, test | 1 | no exact mention | ci.yml | yes |
| horizon-platform | crates/horizon-platform | lib | 0 | yes | launcher.yml | yes |
| horizon-polytone | crates/horizon-polytone | lib | 0 | yes | no exact mention | yes |
| horizon-port-pack | crates/horizon-port-pack | custom-build, lib, test | 1 | yes | launcher.yml | yes |
| horizon-port-pack-cli | crates/horizon-port-pack-cli | bin | 0 | no exact mention | no exact mention | yes |
| horizon-pregen | crates/horizon-pregen | lib | 0 | no exact mention | no exact mention | yes |
| horizon-prepare | crates/horizon-prepare | bin, custom-build, lib, test | 1 | yes | ci.yml, game-build.yml, launcher.yml, mojang-republish.yml, parity-fuzz.yml, parity-hosted.yml, parity.yml | yes |
| horizon-protocol | crates/horizon-protocol | example, lib, test | 5 | yes | launcher.yml | yes |
| horizon-relay | crates/horizon-relay | bin, lib, test | 1 | yes | no exact mention | yes |
| horizon-release-sign | crates/horizon-release-sign | bin, lib, test | 1 | yes | launcher.yml, nightly-build.yml, sdk-publish.yml | yes |
| horizon-server | crates/horizon-server | bin, custom-build, lib | 0 | yes | ci.yml, game-build.yml, nightly-build.yml | yes |
| horizon-server-files | crates/horizon-server-files | example, lib | 0 | yes | launcher.yml | yes |
| horizon-server-launch | crates/horizon-server-launch | lib | 0 | no exact mention | launcher.yml | yes |
| horizon-shader-api | crates/horizon-shader-api | bin, lib, test | 1 | yes | launcher.yml | yes |
| horizon-shaders | crates/horizon-shaders | lib, test | 2 | yes | no exact mention | yes |
| horizon-simd | crates/horizon-simd | lib | 0 | yes | launcher.yml | yes |
| horizon-system | crates/horizon-system | lib | 0 | yes | launcher.yml | yes |
| horizon-telemetry | crates/horizon-telemetry | lib, test | 1 | yes | launcher.yml, telemetry-server.yml | yes |
| horizon-theme | crates/horizon-theme | lib | 0 | yes | launcher.yml | yes |
| horizon-threads | crates/horizon-threads | example, lib | 0 | yes | ci.yml, launcher.yml | yes |
| horizon-world | crates/horizon-world | bin, example, lib, test | 2 | yes | ci.yml, launcher.yml | yes |
| web-support | crates/web-support | lib | 0 | no exact mention | no exact mention | yes |
| xtask | xtask | bin, test | 2 | yes | game-build.yml, perf-wasm.yml | yes |

## Inventory signals

- 29 packages declare at least one explicit Cargo test target; total explicit test targets: 107.
- 44 package names or path leaves appear as exact tokens in `docs/architecture.md`.
- 47 packages have an exact package-name or path reference in a tracked workflow.
- 2 packages are workspace members without literal entries in `workspace.members`: horizon-discord, horizon-official-servers.

## Method and next use

- Package and test-target counts come from `cargo metadata --no-deps --format-version 1 --locked`; no build or dependency download was requested. The shared checkout had a dependency-only edit in `crates/horizon-client/Cargo.toml` and an untracked `crates/horizon-game-web/build.rs`; the latter's `custom-build` target was removed from this committed-baseline index because the file is absent from the source commit.
- Documentation/workflow columns use exact lexical matching against `docs/architecture.md` and workflow files tracked at the snapshot commit. These matches are triage hints, not semantic completeness checks.
- For P1-1, reconcile the no-match rows with grouped architecture documentation and generic CI selectors, then link each package to its true owner docs, test layers, and workflow evidence. Measure coverage per meaningful subsystem; do not infer zero tests or zero coverage from this table.
