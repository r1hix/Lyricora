# Decisions & Defers Log

Record architectural **decisions** and **defers** made by agents during development. Keep entries concise and append newest entries at the top.

---

## Decisions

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
