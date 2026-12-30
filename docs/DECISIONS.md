# Decisions & Defers Log

Record architectural **decisions** and **defers** made by agents during development. Keep entries concise and append newest entries at the top.

---

## Decisions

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

### 2026-12-30 — Graphify indexing for Rust
- **Deferred**: Confirming `graphify extract --code-only` covers `core/` Rust sources.
- **Why**: Unverified; no Rust code exists yet.
- **Revisit**: End of Phase 1.
