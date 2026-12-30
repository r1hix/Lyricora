# Lyricora Cross-Platform Architecture Spec (Rust Core + Native Shells)

**Goal**: Make Lyricora cross-platform (macOS, Windows, Linux) with **zero Chromium** while keeping the existing native SwiftUI + AppKit macOS experience (`TouchBarService`, `TouchBarLyricsView`, vibrancy, `WindowManager`) intact.

**Architecture**: Shared Rust core (`lyricora-core`) + thin OS-specific native UI shells.

```text
lyricora/
├── core/                      # Shared Rust library (lyricora-core)
│   ├── Cargo.toml
│   ├── build_xcframework.sh   # Universal xcframework + UniFFI Swift bindings builder
│   └── src/
│       ├── lib.rs             # UniFFI exports & LyricoraCore facade
│       ├── bin/uniffi-bindgen.rs # Pinned UniFFI CLI wrapper (`bindgen` feature)
│       ├── models.rs          # Track, LyricLine, LyricWord, LyricsPayload, PlaybackStatus
│       ├── sync.rs            # Active line/word engine & RTL detection (pure, host clock)
│       ├── lrc.rs             # Standard & enhanced word-level LRC parser
│       ├── cache.rs           # In-memory + atomic JSON disk cache with TTLs
│       ├── lyrics.rs          # LRCLIB fetching, retry, dedup, cancellation
│       ├── artwork.rs         # iTunes Search artwork fallback lookup
│       └── platform.rs        # Traits: PlaybackObserver (host -> core)
├── platform-media/            # Rust media observers for Windows/Linux only (Phase 3)
│   ├── Cargo.toml             # Standalone crate (no root workspace); target-gated zbus/windows
│   └── src/
│       ├── lib.rs             # Re-exports & current_platform_backend_name()
│       ├── error.rs           # MediaError
│       ├── filter.rs          # Spotify-only MPRIS/SMTC filters
│       ├── adapter.rs         # MediaEventEmitter, MonotonicClock, MediaSessionAdapter
│       ├── linux_mapping.rs   # Cross-platform MPRIS normalization & unit tests
│       ├── linux.rs           # #[cfg(target_os = "linux")] MprisSpotifyObserver (zbus 6)
│       ├── windows_mapping.rs # Cross-platform SMTC normalization & unit tests
│       └── windows.rs         # #[cfg(target_os = "windows")] SmtcSpotifyObserver (windows 0.101)
├── .github/workflows/ci.yml   # Cross-platform CI matrix (ubuntu, windows, macos) + Swift tests
├── bindings/                  # UniFFI-generated Swift bindings (gitignored build output)
├── Sources/                   # macOS SwiftUI + AppKit shell (unchanged UX)
├── apps/
│   └── desktop/               # Single Windows + Linux shell (Slint or iced)
└── docs/
    ├── CROSS_PLATFORM_RUST_SPEC.md
    └── DECISIONS.md
```

---

## Cross-Cutting Contracts

These apply to every phase.

### Ownership boundaries
| Concern | Lives in | Notes |
|---|---|---|
| Models, LRC parsing, lyric fetch/cache, active line/word math | **Rust core** | Pure, deterministic, unit-tested |
| Playback source (macOS) | **Swift** (`SpotifyObserver`) | Keeps `DistributedNotificationCenter` + `NSAppleScript` + iTunes artwork lookup. Pushes events into the core via UniFFI. Rust media observers are **not** used on macOS. |
| Playback source (Windows/Linux) | **Rust** (`platform-media/`) | SMTC / MPRIS, pushing the same normalized events |
| Rendering (`KaraokeTextRenderer`, Ambient, Mini HUD, Touch Bar) | **Shells** | Never in the core |
| Window management (`WindowManager`) | **macOS shell only** | AppKit/`NSScreen`-specific; no protocol, no Rust equivalent |
| Sleep prevention | **Shells only** | OS side effect; not a core trait |
| UI-only enums (`ViewMode`, `TouchBarLyricsMode`) | **Shells** | Do not cross FFI |

### Type naming (single source of truth)
Core types mirror the current Swift names: `Track`, `LyricWord`, `LyricLine`, `LyricsPayload`, `PlaybackStatus`, plus a core-only `PlaybackSnapshot` (status + track + position + host timestamp). `PlaybackState.swift` currently imports SwiftUI and mixes UI enums (`ViewMode`, `TouchBarLyricsMode`) with data types; split it so data types are FFI-ready first.

### Clock & interpolation
The core **never reads a clock**. The host passes a monotonic timestamp (nanoseconds) with every event and every sync query (`active_line(snapshot, now_ns)`). This keeps `sync.rs` fully deterministic in tests. Karaoke fill animation stays in each shell's render loop, fed by core-computed word progress.

### Async & threading
- Core exposes a **blocking** fetch API plus an optional UniFFI async variant; the core owns a private `tokio` runtime. The host never provides a runtime.
- Swift calls core fetches from a detached `Task`, then hops to `@MainActor` to mutate `@Observable` state.
- Never call into the core from `init()` or property initializers of `@Observable` types (see AttributeGraph re-entrancy rule in [AGENTS.md](../AGENTS.md)).
- Callbacks from core to host (if any) are delivered on a non-main thread; hosts must hop to their UI thread.

### Persistence & settings
- Core takes a **host-provided cache directory** at construction (macOS: `~/Library/Caches/Lyricora`, Windows: `%LOCALAPPDATA%\Lyricora\cache`, Linux: `$XDG_CACHE_HOME/lyricora`).
- Cache key: normalized `artist|title|album|duration`. Negative results cached with a short TTL (e.g. 1 hour); positive results with a long TTL (e.g. 30 days).
- User settings are **shell-owned** (macOS keeps `UserDefaults`, including the Touch Bar mode key; desktop shell uses a small JSON/TOML file). The core holds no settings.

### Lyrics provider policy
- Provider: **LRCLIB** (as currently implemented in `LyricsService`).
- Send a descriptive `User-Agent` (`Lyricora/<version>`), 8 s request timeout, max 2 retries with backoff on network/5xx errors, no retry on 404.
- Prefer synced lyrics; if only plain lyrics exist, return them as unsynced (`is_synced = false`) and shells render them statically.
- Concurrent requests for the same key are de-duplicated; a track change cancels any in-flight fetch for the previous track.

### Playback source filtering (non-macOS)
Windows/Linux observers **filter to Spotify only** by default (SMTC app ID containing `Spotify`; MPRIS bus name `org.mpris.MediaPlayer2.spotify`) to match macOS behavior. An "any player" mode is deferred (see Defers). Artwork: use the player's provided art URL first; fall back to the same iTunes Search lookup used on macOS, implemented once in the core (`lyrics.rs` sibling `artwork.rs`) and shared by desktop shells.

### Branch & `master` hygiene
`core/`, `bindings/` handling and `Package.swift` changes must keep `master` buildable by end users: `master` must be allowed to contain `core/` (needed by `build_app.sh`) and a prebuilt-or-buildable `lyricora-core`. [AGENTS.md](../AGENTS.md) is updated accordingly (see Phase 2). `apps/` and `platform-media/` stay on `dev` only until Phase 5.

---

## Ordered Execution Plan for Agents

Follow these phases **in order**. Do not skip ahead until the current phase's exit criteria pass. Branch from `dev` using the naming rules in [AGENTS.md](../AGENTS.md) and log every architectural decision or deferred item in [DECISIONS.md](DECISIONS.md). After structural changes, rebuild the graphify index per AGENTS.md; if graphify does not index Rust, log a Defer.

---

### Phase 0: macOS Decoupling Prep
**Branch**: `refactor/core-decoupling-protocols`

1. Split `PlaybackState.swift` so data types (`PlaybackStatus`, `Track`) live in a Foundation-only file with no SwiftUI import; keep `ViewMode` / `TouchBarLyricsMode` in a UI file.
2. Extract protocols only for what the core will consume:
   - `PlaybackSource` (protocol; `SpotifyObserver` conforms): emits track/status/position updates.
   - `LyricsProviding` (protocol; `LyricsService` conforms): fetch lyrics for a `Track`.
3. Leave `SleepPreventerService` and `WindowManager` as concrete AppKit-side types (no protocols needed).
4. Keep `TouchBarService` and `TouchBarLyricsView` strictly gated under `#if os(macOS)`.
5. Verify no behavior changes on macOS.

**Exit Criteria**:
- `./build_app.sh` succeeds.
- Existing tests in `Tests/LyricoraTests/` pass.
- Manual QA checklist (below) passes.

---

### Phase 1: Scaffold `lyricora-core` (Rust)
**Branch**: `feat/rust-core-scaffold`

1. Create `core/` as a Rust library crate (`crate-type = ["lib", "staticlib", "cdylib"]`).
2. Add `uniffi`, `serde`, `reqwest` (rustls, no native-tls/webview), `tokio`, `thiserror`.
3. Define models matching `LyricModels.swift` and the data half of `PlaybackState.swift`: `Track`, `LyricLine`, `LyricWord`, `LyricsPayload`, `PlaybackStatus`, `PlaybackSnapshot`.
4. Port pure logic with unit tests:
   - LRC / synced lyrics parsing (including word-level timing where present).
   - Active line and karaoke progress (`sync.rs`) using host-supplied timestamps.
   - LRCLIB fetching and disk/in-memory caching per the contracts above.
   - Artwork lookup (`artwork.rs`).
5. Define `PlaybackObserver` in `platform.rs` (host/OS adapters push normalized events into core): `TrackChanged`, `PlaybackStateChanged`, `PositionUpdated`.

**Exit Criteria**:
- `cargo test` passes in `core/`; line coverage of `sync.rs` and the LRC parser ≥ 90% (measured with `cargo llvm-cov`).
- Network code tested against a mocked HTTP server (no live calls in tests).
- No macOS-only or Chromium/webview dependencies in `core/Cargo.toml`.

---

### Phase 2: Generate Swift Bindings & Wire macOS Shell
**Branch**: `feat/macos-rust-core-bridge`

1. Configure UniFFI to generate Swift bindings plus C header/modulemap.
2. Build integration:
   - Compile for `aarch64-apple-darwin` and `x86_64-apple-darwin`, combine with `lipo`, and package as an **xcframework** consumed by `Package.swift` as a binary/system target.
   - Generated Swift bindings are **gitignored** (`bindings/`) and regenerated by `build_app.sh`; `build_app.sh` requires `cargo` and fails with a clear message if missing.
3. Update [AGENTS.md](../AGENTS.md) so `master` may contain `core/` (and the build script steps above), while still forbidding `Tests/`, `graphify-out/`, and test targets.
4. Replace internal logic in `LyricsService` and pure sync calculations in Swift with core calls; `SpotifyObserver` remains Swift and pushes events into the core.
5. Keep **all** macOS UI untouched: `MiniHUDView`, `LyricsView`, `AmbientCanvasView`, `AmbientBackdropView`, `TouchBarService`, `TouchBarLyricsView`, `WindowManager`, `WindowDragHandle`. *(Note: during Phase 2 QA, a pre-existing bug in `TouchBarService` mode switching / Off reset and a conflicting `.touchBar` modifier in `ContentView` were fixed — see [DECISIONS.md](DECISIONS.md).)*

**Exit Criteria**:
- `./build_app.sh` produces a working `./build/Lyricora.app` on a clean checkout of `master`.
- `cargo test` and `swift test` pass.
- Manual QA checklist passes with no regressions.

---

### Phase 3: Cross-Platform Playback Backends (Non-macOS)
**Branches**: `feat/platform-media-scaffold`, `feat/platform-media-linux-mpris`, `feat/platform-media-windows-smtc`, `feat/ci-cross-platform-checks`, `fix/platform-media-linux-zbus`, `fix/platform-media-windows-smtc` *(all merged to `dev`)*

Implement OS media session observers in `platform-media/` (standalone crate with path dependency on `../core`, target-gated dependencies; not compiled on macOS):
- **Shared scaffold**: `MediaEventEmitter<O: PlaybackObserver>`, `MonotonicClock`, `MediaSessionAdapter`, `poll_once`, and Spotify-only filters (`filter.rs`).
- **Windows**: SMTC via `windows = "0.101"` (`Foundation`, `Foundation_Collections`, `Media_Control`), plus cross-platform `windows_mapping.rs`.
- **Linux**: MPRIS over D-Bus via `zbus = "6.11"` (`tokio`, `proxy`), plus cross-platform `linux_mapping.rs`.

Emit the normalized events defined in `platform.rs`, filtered to Spotify per the contracts above.

**Exit Criteria**:
- Trait-based mock tests and cross-platform mapping tests pass on all platforms (19/19 in `platform-media`, verified in GitHub Actions across `ubuntu-latest`, `windows-latest`, and `macos-latest`).
- Compiles cleanly behind `cfg` gates without breaking macOS builds (`cargo tree` asserts neither `zbus` nor `windows` leaks into macOS).

---

### Phase 4: Windows & Linux Native UI Shell (Zero Chromium)
**Branch**: `feat/desktop-shell-slint` *(or `feat/desktop-shell-iced`; log choice in `DECISIONS.md`)*

0. **Feasibility spike (do first, time-boxed)**: with Slint and iced, verify on Windows 11, Ubuntu (X11), and Ubuntu (Wayland): frameless + transparent window, always-on-top, click-through/drag, and backdrop blur. Record results and the chosen toolkit in `DECISIONS.md`. Known risks: always-on-top is unreliable on Wayland; native blur may be unavailable, in which case Ambient mode uses a pre-blurred artwork texture instead.
1. Choose **one** GPU-rendered Rust toolkit. Do **not** use Electron, CEF, or WebView2/Tauri.
2. Create a single `apps/desktop/` crate for Windows and Linux consuming `lyricora-core` and `platform-media` directly (platform differences behind `cfg`).
3. Implement views incrementally:
   - **Milestone A**: Frameless always-on-top Mini HUD with active lyric line.
   - **Milestone B**: Full Overlay with scrolling synced lyrics and drag handle.
   - **Milestone C**: Ambient Canvas with backdrop (blur or fallback) and karaoke fill.
4. Wire sleep prevention in the shell (`SetThreadExecutionState` on Windows, D-Bus ScreenSaver/Inhibit on Linux).

**Exit Criteria**:
- Runs on Windows and Linux with no Chromium/webview dependency (verified via dependency tree/`cargo tree`).
- During continuous playback in Full Overlay: average CPU < 2% on a reference mid-range laptop and resident memory < 100 MB over a 10-minute run.

---

### Phase 5: Packaging & Release Pipeline
**Branch**: `feat/ci-cross-platform-build`

1. Keep `master` clean per [AGENTS.md](../AGENTS.md).
2. Build/packaging scripts and CI for:
   - macOS: `./build_app.sh` (`.app` with bundled core); code signing and notarization when credentials are available (otherwise documented as unsigned).
   - Windows: installer or portable `.exe`; Authenticode signing if a certificate is available.
   - Linux: AppImage or binary tarball.
3. Document build prerequisites (`rustup`, platform toolkits) in `README.md`.
4. Run a dependency license review (`cargo deny` or equivalent) and add attribution to the README.

**Exit Criteria**:
- Reproducible release builds on macOS, Windows, and Linux from CI.

---

## macOS Manual QA Checklist (Phases 0 and 2)

- [ ] Track change from Spotify updates lyrics within 1 s.
- [ ] Pause/resume and seek keep the active line in sync.
- [ ] Mini HUD, Full Overlay, and Ambient Canvas transitions preserve on-screen bounds and restore frame.
- [ ] Karaoke word fill animates smoothly.
- [ ] Touch Bar appears, updates, and survives mode changes.
- [ ] Display-sleep prevention toggle works and persists across relaunch.
- [ ] Tracks without synced lyrics render gracefully; offline launch does not crash.
