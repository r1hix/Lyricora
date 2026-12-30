# Decisions & Defers Log

Record architectural **decisions** and **defers** made by agents during development. Keep entries concise and append newest entries at the top.

---

## Decisions

### 2026-12-30 — Phase 4 Step 0: Selected `iced 0.14` over `slint 1.19` for Windows & Linux shell
- **Context**: Completed the time-boxed Phase 4 Step 0 feasibility spike (`feat/desktop-shell-spike`, `9f29042`) comparing `iced 0.14.0` and `slint 1.19.1` on macOS (compile/dep audit) and Kali Linux (Xfce on X11) for frameless, transparent, always-on-top, draggable, click-through overlay behavior.
- **Decision**:
  - Chose **`iced 0.14`** (`apps/desktop/`, branch `feat/desktop-shell-iced`) as the single cross-platform Windows & Linux GPU-rendered desktop shell (zero Chromium/webview).
  - Rationale:
    - **License compatibility**: `iced 0.14.0` is **MIT** (matching Lyricora's MIT license cleanly for Phase 5 `cargo deny`), whereas `slint 1.19.1` is `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0` (requiring either GPLv3 or a Slint UI attribution badge).
    - **Smaller footprint & build speed**: `iced` pulls 201 unique crates (16s cold check) vs `slint`'s 345 crates (68s cold check, which also required significantly more disk space on a constrained Kali VM).
    - **First-class overlay API**: `iced 0.14` provides native `window::Settings { decorations, transparent, blur, level }`, `window::drag`, `window::set_level`, and `window::enable_mouse_passthrough` / `disable_mouse_passthrough` without unstable backend flags, whereas Slint required `unstable-winit-030` (`WinitWindowAccessor`).
    - **VM/software fallback**: `iced` includes `tiny-skia` alongside `wgpu` out of the box.
- **Rejected Alternatives**:
  - `slint 1.19`: viable on Kali X11, but heavier dependency/build footprint, unstable winit accessor for overlay controls, and non-MIT licensing constraints.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Phase 3 (Windows): SMTC observer (`windows` 0.101) with cross-platform mapping module
- **Context**: Implementing the Windows SMTC playback backend in `platform-media/` while keeping macOS/Linux builds free of WinRT dependencies and keeping mapping logic testable on all platforms.
- **Decision**:
  - Put `windows = "0.101"` (`Foundation`, `Foundation_Collections`, `Media_Control`) under `[target.'cfg(target_os = "windows")'.dependencies]` so non-Windows builds never fetch or compile WinRT crates.
  - Split pure SMTC normalization (`windows_mapping.rs`: `PlaybackStatus` mapping, 100 ns `TimeSpan` tick conversion relative to `start_time_100ns`, deterministic `smtc:` track ID synthesis, Spotify session selection) out of `#[cfg(target_os = "windows")] pub mod windows` so all mapping tests execute on macOS and Linux.
  - Emit `artwork_url: None` from SMTC so desktop shells fall back to `lyricora-core`'s shared iTunes Search lookup (`artwork.rs`) rather than decoding WinRT thumbnail streams inside the observer.
  - Use synchronous WinRT `TypedEventHandler` callbacks with token cleanup on detach/shutdown, avoiding an extra Tokio runtime requirement on Windows.
- **Rejected Alternatives**:
  - Decoding SMTC thumbnail `IRandomAccessStreamReference` to disk/data URLs inside `platform-media`: adds extra WinRT stream/storage features and diverges from the spec's iTunes fallback.
  - Putting `windows` in unconditional `[dependencies]`: breaks non-Windows builds.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Phase 3 (Linux): MPRIS D-Bus observer (`zbus` 6) with cross-platform mapping module
- **Context**: Implementing the Linux MPRIS playback backend in `platform-media/` while ensuring tests execute on macOS and D-Bus dependencies are never built on macOS or Windows.
- **Decision**:
  - Put `zbus = "6.11"` (with `default-features = false, features = ["tokio"]`), `futures-util`, and `tokio` under `[target.'cfg(target_os = "linux")'.dependencies]` so non-Linux builds never fetch or compile D-Bus crates.
  - Split pure MPRIS normalization (`linux_mapping.rs`: `PlaybackStatus`, microsecond-to-second clamping, `/com/spotify/track/<id>` → `spotify:track:<id>`, artist joining, artwork URL trimming, `NameOwnerChanged` classification) out of `#[cfg(target_os = "linux")] pub mod linux` so all mapping tests execute on macOS and Windows.
  - In `linux.rs`, use `DBusProxy::list_names()` + `receive_name_owner_changed()`, `PropertiesProxy::receive_properties_changed()`, and `Seeked` signal streaming on `org.mpris.MediaPlayer2.Player`, re-syncing state on attach to avoid missing transitions between discovery and subscription.
- **Rejected Alternatives**:
  - Putting `zbus` in unconditional `[dependencies]`: breaks Windows builds and bloats macOS dependencies.
  - Gating MPRIS parsing helpers behind `cfg(target_os = "linux")`: would prevent unit tests from verifying MPRIS mapping on macOS dev machines.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Cross-platform GitHub Actions CI for `dev`
- **Context**: Phase 3 adds `#[cfg(target_os = "linux")]` (`zbus`) and `#[cfg(target_os = "windows")]` (`windows`) backends that cannot be compiled on local macOS toolchains.
- **Decision**:
  - Add `.github/workflows/ci.yml` targeting `push` and `pull_request` on `dev` (plus `workflow_dispatch`) with a `rust` matrix across `ubuntu-latest`, `windows-latest`, and `macos-latest`, plus a `macos-swift` job running `./core/build_xcframework.sh` and `swift test`.
  - Gate `platform-media` steps on `hashFiles('platform-media/Cargo.toml') != ''` so CI succeeds on `dev` both before and after `feat/platform-media-scaffold` lands.
  - On macOS, assert via `cargo tree` that neither `zbus` nor `windows` enters the `platform-media` dependency graph.
  - Keep release packaging, signing, and installers scoped to Phase 5 (`feat/ci-cross-platform-build`).
- **Rejected Alternatives**:
  - Installing Linux/Windows cross-compile toolchains only on macOS runners: native runners verify WinRT and D-Bus targets directly with less setup fragility.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Phase 3: Standalone `platform-media/` crate and event emitter scaffold
- **Context**: Starting Phase 3 of the Rust cross-platform migration with separate feature branches per component (scaffold, Linux MPRIS, Windows SMTC) while keeping `master` and macOS builds untouched.
- **Decision**:
  - Kept `platform-media/` as a standalone crate (`lyricora-platform-media`) with a path dependency `lyricora-core = { path = "../core" }` instead of introducing a root Cargo workspace, so `master` continues to exclude `platform-media/` until Phase 5 without breaking `core/`.
  - Split Phase 3 into separate feature branches: `feat/platform-media-scaffold` (shared abstractions & mock tests), `feat/platform-media-linux-mpris` (off scaffold), and `feat/platform-media-windows-smtc` (off scaffold).
  - Centralized Spotify-only filtering in `filter.rs` (`org.mpris.MediaPlayer2.spotify` plus instance-qualified `.spotify.<instance>` on Linux, rejecting `spotifyd`; case-insensitive substring `"spotify"` on Windows SMTC `SourceAppUserModelId`).
  - Added `MediaEventEmitter<O: PlaybackObserver>` with deterministic `MonotonicClock` injection and `MediaSessionAdapter` + `poll_once` for trait-based mock testing against `CorePlaybackState`.
- **Rejected Alternatives**:
  - Root Cargo workspace listing `core` and `platform-media`: would pollute `master` or break builds when `platform-media/` is excluded on `master`.
  - Bundling scaffold, Linux MPRIS, and Windows SMTC into a single branch: harder to review and violates per-feature branching.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Phase 2 QA fix: Touch Bar mode switching and off-mode reset
- **Context**: QA found two pre-existing Touch Bar bugs: switching modes from Line by Line left the modal bar stuck, and setting mode to Off did not dismiss the override back to macOS defaults.
- **Decision**:
  - Track `presentedModalTouchBar` separately from `currentTouchBar` (the window bar) so `makeTouchBar()` never clobbers the reference needed to dismiss the system modal Touch Bar.
  - Prefer `dismissSystemModalTouchBar:` (instead of `minimizeSystemModalTouchBar:`) when tearing down the modal bar, and always dismiss + retract Control Strip presence (`DFRElementSetControlStripPresenceForIdentifier(false)`) *before* removing the system tray item.
  - Reset `DFRSystemModalShowsCloseBoxWhenFrontMost(true)`, `NSApp.touchBar = nil`, and `window.touchBar = nil` in `.off` mode so macOS restores its default Touch Bar.
  - Removed the redundant SwiftUI `.touchBar` modifier from `ContentView` (which conflicted with `TouchBarService` / `LyricoraWindow.makeTouchBar()`).
- **Ref**: [TouchBarService.swift](../Sources/Lyricora/Services/TouchBarService.swift)

### 2026-12-30 — Phase 2: UniFFI Swift bindings, xcframework, and macOS bridge
- **Context**: Wiring the macOS SwiftUI + AppKit shell to `lyricora-core` without changing any macOS UI files.
- **Decision**:
  - Added an optional `bindgen` feature (`uniffi/cli`) and `core/src/bin/uniffi-bindgen.rs` so binding generation always matches the pinned `uniffi` crate version without requiring a global `uniffi-bindgen` install.
  - Added `core/build_xcframework.sh` (invoked by `build_app.sh`): builds `aarch64-apple-darwin` and `x86_64-apple-darwin` release staticlibs with `MACOSX_DEPLOYMENT_TARGET=14.0`, combines with `lipo`, generates Swift bindings + C header + modulemap into gitignored `bindings/`, and packages `bindings/LyricoraCoreFFI.xcframework`.
  - Named the SwiftPM bindings target `LyricoraCoreBindings` (instead of `LyricoraCore`) to avoid Swift namespace shadowing with the UniFFI `class LyricoraCore`.
  - Linked `Security`, `CoreFoundation`, and `SystemConfiguration` on `LyricoraCoreBindings` for `rustls-platform-verifier` / `aws-lc-rs`.
  - Added lazy, thread-safe `CoreBridge` pointing cache storage at `~/Library/Caches/Lyricora`, with deterministic UUID mapping (`stableUUID`) to preserve SwiftUI identity while leaving existing SwiftUI views untouched.
  - Delegated `LyricsService` fetching/LRC parsing, `LyricModels` sync/RTL/surrounding-lines logic, and `SpotifyObserver.interpolatedPosition` to `lyricora-core`; `SpotifyObserver` stays in Swift and pushes `PlaybackEvent`s into the core.
  - Updated `AGENTS.md` to document `core/` and `LyricoraCoreBindings` in `Package.swift` for `master` while keeping `Tests/`, `bindings/`, `graphify-out/`, and test targets forbidden on `master`.
- **Rejected Alternatives**:
  - Global `cargo install uniffi-bindgen`: risks version skew across developer machines and CI.
  - Renaming SwiftUI views' model `id` from `UUID` to `String`: would violate Phase 2's goal of keeping all macOS UI files untouched.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Phase 1: `lyricora-core` implementation choices
- **Context**: Scaffolding the shared Rust core library (`core/`) with UniFFI 0.33, `reqwest` 0.13 (`rustls`), `tokio` 1.55, `serde`, `thiserror`, and `regex`.
- **Decision**:
  - Split `lrc.rs` and `cache.rs` into focused sibling modules alongside `models.rs`, `sync.rs`, `lyrics.rs`, `artwork.rs`, and `platform.rs` for readability and targeted coverage measurement.
  - Persistent disk cache TTL checks take host-supplied `now_unix_secs: u64` (separate from monotonic `now_ns: u64` used by `sync.rs`) because monotonic timestamps reset across reboots while the core never reads a clock.
  - Cache filenames use a deterministic 128-bit FNV-1a hex hash (zero extra crypto dependencies); atomic writes use a `.json.tmp` rename.
  - `LyricLine` and `LyricWord` use deterministic string IDs (`l-{i}-{start_ms}`, `w-{line}-{word}-{start_ms}`) instead of adding a `uuid` dependency.
  - `LyricoraCore` exposes `fetch_*_async` without `#[uniffi::export(async_runtime = "tokio")]`: it spawns work onto the core's private `tokio::runtime::Runtime` and awaits a `oneshot::Receiver`, guaranteeing the host never needs to supply a Tokio runtime.
  - `clean_display_lyric` collapses repeated whitespace after stripping `<MM:SS.xx>` word tags so enhanced LRC lines render cleanly.
  - Enhanced LRC parser also supports multi-timestamp chorus lines (`[00:10.00][00:30.00] text`) while keeping mid-line brackets intact.
  - Confirmed `graphify extract . --code-only` indexes `core/src/*.rs` (361 → 560 nodes, 741 → 1215 edges, 25 → 28 communities).
  - Measured line coverage using `RUSTFLAGS="-C instrument-coverage"` + `xcrun llvm-cov` (same LLVM backend as `cargo-llvm-cov`, which is not installed locally): `sync.rs` 96.65%, `lrc.rs` 99.17%, total 93.28%.
- **Rejected Alternatives**:
  - Adding `uuid` or `sha2` crates for local IDs and cache filenames: unnecessary dependencies when deterministic formats suffice.
  - Caching transient network/5xx errors as negative results: would block lyrics loading for an hour after a brief offline blip.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Phase 0: macOS decoupling layout and protocols
- **Context**: Preparing `Sources/Lyricora/` for `lyricora-core` without changing macOS behavior.
- **Decision**:
  - Kept `PlaybackStatus` and `Track` in Foundation-only `Models/PlaybackState.swift`; moved `ViewMode` and `#if os(macOS)`-gated `TouchBarLyricsMode` to `Models/UIModes.swift`.
  - Added `@MainActor` `PlaybackSource` and `LyricsProviding` protocols in `Services/ServiceProtocols.swift` matching the existing state/interpolation/fetch surface of `SpotifyObserver` and `LyricsService`, with zero view-layer churn.
  - Branched `refactor/core-decoupling-protocols` from `docs/rust-spec-review-fixes` (`690b435`) because `dev` did not yet contain the revised spec.
  - Wrapped `TouchBarService.swift`, `TouchBarLyricsView.swift`, `ContentView`'s Touch Bar usage, and `testTouchBarModes` in `#if os(macOS)`.
- **Rejected Alternatives**:
  - Changing SwiftUI views from concrete `@Bindable SpotifyObserver` / `LyricsService` to existential/generic protocols in Phase 0: unnecessary churn before Phase 2 wires `lyricora-core`.
  - Adding an event-emitter callback hook on `PlaybackSource` in Phase 0: would be unused until Phase 1/2 defines the UniFFI `PlaybackObserver` contract.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Rust spec review: boundaries and contracts
- **Context**: Review of the Rust spec found gaps against the real Swift code.
- **Decision**:
  - macOS playback observation stays in Swift (`SpotifyObserver`) and pushes events into the core; Rust media observers are Windows/Linux only.
  - Phase 0 protocols are limited to `PlaybackSource` and `LyricsProviding`; `WindowManager` and sleep prevention stay concrete and shell-side.
  - The core never reads a clock; hosts pass monotonic timestamps.
  - Core owns a private `tokio` runtime and exposes blocking plus async fetch APIs.
  - Core takes a host-provided cache directory; settings are shell-owned.
  - Windows/Linux share one `apps/desktop/` crate; non-macOS observers filter to Spotify.
  - macOS integration uses an xcframework (lipo universal); `bindings/` is gitignored; `master` may contain `core/`.
- **Rejected Alternatives**:
  - Protocol for `WindowManager`: pure AppKit wrapper, no value for Rust.
  - Host-owned async runtime: pushes complexity into Swift and risks AttributeGraph issues.
  - Separate `apps/windows` and `apps/linux`: duplicated code for the same toolkit.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

### 2026-12-30 — Shared Rust Core + Native Shells (Zero Chromium)
- **Context**: Making Lyricora cross-platform (macOS, Windows, Linux) while preserving native macOS features (Touch Bar, vibrancy, `WindowManager`) with strictly zero Chromium.
- **Decision**: Use a shared Rust core (`lyricora-core`) with UniFFI bindings for the existing SwiftUI + AppKit macOS app, and a thin GPU-rendered native shell (Slint or iced) for Windows and Linux.
- **Rejected Alternatives**:
  - Electron / CEF: Uses Chromium.
  - Tauri: Uses `WebView2` (Chromium-based) on Windows; cannot force WebKit on Windows without bundling it manually.
- **Ref**: [CROSS_PLATFORM_RUST_SPEC.md](CROSS_PLATFORM_RUST_SPEC.md)

---

## Defers

### 2026-12-30 — Phase 4 Step 0: Windows 11 & Wayland live overlay QA
- **Deferred**: Hands-on interactive testing of `iced 0.14` overlay window behavior (frameless transparency, always-on-top, click-through, native blur) on Windows 11 and Ubuntu Wayland.
- **Why**: Only macOS and a Kali Linux VM (Xfce on X11) were available during Step 0; both Windows and Linux targets are compile-verified in GitHub Actions CI.
- **Revisit**: During Phase 4 Milestones B–C / before Phase 4 exit criteria sign-off when a Windows 11 / Wayland test host is available.

### 2026-12-30 — "Any media player" mode on Windows/Linux
- **Deferred**: Observing non-Spotify players via SMTC/MPRIS.
- **Why**: macOS is Spotify-only; parity first.
- **Revisit**: After Phase 4 exit criteria pass.

### 2026-12-30 — Wayland always-on-top and native backdrop blur
- **Deferred**: Guaranteed always-on-top on Wayland; native blur on Windows/Linux.
- **Why**: Toolkit/compositor support is uncertain; fallback (pre-blurred artwork) specified.
- **Revisit**: Phase 4 feasibility spike results.

### 2026-12-30 — Graphify indexing for Rust *(Resolved in Phase 1)*
- **Status**: Resolved — `graphify extract . --code-only` indexes `core/src/*.rs` natively via AST extraction (28 communities, 560 nodes, 1215 edges).
