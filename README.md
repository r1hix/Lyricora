<p align="center">
  <img src="Resources/AppIcon.png" alt="Lyricora Icon" width="128" height="128" />
</p>

# Lyricora 🎵 ✨

> **Made by [r1hix](https://github.com/r1hix)**  
> High-performance, battery-efficient, native macOS menu bar and living floating lyrics visualizer for Spotify.

[![macOS 14+](https://img.shields.io/badge/macOS-14.0%2B%20Sonoma%20%2F%20Sequoia-black?style=flat-square&logo=apple)](https://apple.com)
[![Swift 5.10+](https://img.shields.io/badge/Swift-5.10%2B-F05138?style=flat-square&logo=swift)](https://swift.org)
[![Rust](https://img.shields.io/badge/Rust-lyricora--core%20(UniFFI)-000000?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![Spotify](https://img.shields.io/badge/Spotify-Native%20Sync-1DB954?style=flat-square&logo=spotify)](https://spotify.com)
[![GitHub](https://img.shields.io/badge/GitHub-Lyricora-blue?style=flat-square&logo=github)](https://github.com/r1hix/Lyricora.git)

---

<p align="center">
  <img src="Screenshots/SS_AmbientMode.png" alt="Lyricora Ambient Canvas Visualizer" width="100%" />
</p>

---

## 🌟 Highlights

**Lyricora** is an ultra-fluid, native macOS application built with SwiftUI, AppKit, CoreGraphics, and a shared Rust core (`lyricora-core` via UniFFI). It transforms your Spotify listening experience with real-time synchronized karaoke lyrics, interactive dynamic backdrops, Touch Bar support, and seamless overlay modes.

- **Zero-Polling Event Engine**: Powered entirely by macOS `DistributedNotificationCenter` (`com.spotify.client.PlaybackStateChanged`). Zero background timers, zero shell loops.
- **Monotonic Clock Interpolation**: Sub-millisecond drift correction using monotonic media time (`CACurrentMediaTime()`). When playback pauses, Lyricora drops to **0% CPU usage**.
- **Living 60/120Hz ProMotion Karaoke Typography**: Uses SwiftUI's modern `TextRenderer` API (`KaraokeWordRenderer`) with progressive clip masks and blooming lead glow.
- **Dynamic Ambient Color Mesh**: Samples real-time album artwork via CoreGraphics to compute vibrant, harmonic gradients with hardware-accelerated GPU blur.
- **Interactive Touch Bar Lyrics**: Live streaming karaoke text directly on the MacBook Pro Touch Bar with custom control strip integration.
- **Display Sleep Prevention**: Built-in caffeinate toggle using `IOKit.pwr_mgt` to keep your screen awake while listening.

---

## 🎛️ Three Dynamic View Modes

Lyricora adapts seamlessly to your workflow with three tailored presentation modes:

| Mode | Dimensions | Description |
| :--- | :--- | :--- |
| **Mini HUD** | `480 × 72` | Compact floating pill with ultra-thin material, artwork thumbnail, track metadata, active karaoke line, and hover transport controls. |
| **Full Lyrics** | `460 × 680` | Glassmorphic floating window with auto-scrolling lyrics stream, smooth spring physics, click-to-seek, and instrumental detection. |
| **Ambient Canvas** | `900 × 650` / Fullscreen | Immersive stage with living lyrics, breathing album artwork, and radiant color orbs. Transport controls fade automatically on idle. |

### Floating Windows: Full Lyrics & Mini HUD

<table>
  <tr>
    <th width="48%" align="center">Full Lyrics Window (<code>460 × 680</code>)</th>
    <th width="52%" align="center">Mini HUD Floating Pill (<code>480 × 72</code>)</th>
  </tr>
  <tr>
    <td align="center">
      <img src="Screenshots/SS_AllLyricsView.png" alt="Full Lyrics Mode" width="100%" />
      <p><em>Auto-scrolling lyrics stream with blooming active word glow</em></p>
    </td>
    <td align="center">
      <p><strong>Track Metadata & Hover Controls</strong></p>
      <img src="Screenshots/SS_MiniPlayerTitle.png" alt="Mini HUD Track Title" width="100%" />
      <br/><br/>
      <p><strong>Synchronized Karaoke Line</strong></p>
      <img src="Screenshots/SS_MiniPlayer_Lyrics.png" alt="Mini HUD Lyrics" width="100%" />
      <p><em>Ultra-compact floating pill with progress bar and mode toggle</em></p>
    </td>
  </tr>
</table>

---

## 💻 Native Touch Bar Lyrics

Real-time synchronized karaoke lyrics streaming directly across your MacBook Pro Touch Bar, integrated with native AppKit control strip items and media transport controls.

<p align="center">
  <img src="Screenshots/TouchbarLyricsAnimated.gif" alt="MacBook Pro Touch Bar Live Lyrics Animation" width="100%" />
</p>

<details>
  <summary>📸 <strong>View High-Resolution Touch Bar Still</strong></summary>
  <br/>
  <p align="center">
    <img src="Screenshots/SS_ToucbarLyrics.png" alt="Touch Bar Hardware Still" width="100%" />
  </p>
</details>

---

## 🚀 Quick Start

### Prerequisites
- macOS 14.0 (Sonoma) or newer (Apple Silicon & Intel supported)
- Swift 5.10+ / Xcode 15+ (full Xcode required for `xcodebuild -create-xcframework`)
- Rust toolchain (`rustup` / `cargo`) with Apple targets installed:
  ```bash
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  ```
- Spotify Desktop app

### 1. Download & Launch
1. Download **`Lyricora-v1.0.0-macOS.zip`** from [Releases](https://github.com/r1hix/Lyricora/releases).
2. Unzip and drag `Lyricora.app` into `/Applications`.
3. Open `Lyricora.app` and start playing any track in Spotify!

> [!TIP]
> **First-time launch on macOS Gatekeeper**: Because Lyricora is an open-source ad-hoc signed app, right-click (or Control-click) `Lyricora.app` and choose **Open**, then click **Open** in the prompt (or run `xattr -cr /Applications/Lyricora.app` in Terminal).

### 2. Or Build From Source
```bash
git clone https://github.com/r1hix/Lyricora.git
cd Lyricora

# Build Universal Rust xcframework + UniFFI Swift bindings (into gitignored bindings/)
./core/build_xcframework.sh

# Run Rust core, platform-media (dev branch only), & Swift unit tests (Tests/ exists on dev branch)
cargo test --manifest-path core/Cargo.toml
cargo test --manifest-path platform-media/Cargo.toml
swift test

# Build Universal .app bundle (regenerates bindings/, Apple Silicon + Intel)
./build_app.sh

# Launch
open build/Lyricora.app
```

---

## 📂 Project Structure

```
Lyricora/
├── Package.swift                    # SwiftPM manifest (lyricora_coreFFI, LyricoraCoreBindings, Lyricora)
├── build_app.sh                     # Automated universal .app bundler (requires cargo)
├── core/                            # Shared Rust core (lyricora-core, UniFFI)
│   ├── Cargo.toml
│   ├── build_xcframework.sh         # Builds universal xcframework + Swift bindings into bindings/
│   └── src/
│       ├── lib.rs                   # UniFFI facade & private Tokio runtime
│       ├── bin/uniffi-bindgen.rs    # Pinned UniFFI CLI wrapper (optional `bindgen` feature)
│       ├── models.rs                # Track, LyricLine, LyricWord, LyricsPayload, PlaybackSnapshot
│       ├── sync.rs                  # Clock-free active line/word engine & RTL detection
│       ├── lrc.rs                   # Standard & enhanced word-level LRC parser
│       ├── cache.rs                 # In-memory + atomic JSON disk cache with TTLs
│       ├── lyrics.rs                # LRCLIB client (retry, backoff, dedup, cancellation)
│       ├── artwork.rs               # iTunes Search artwork fallback lookup
│       └── platform.rs              # PlaybackObserver trait & CorePlaybackState
├── platform-media/                  # Non-macOS media observers (dev branch only until Phase 5)
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs                   # Crate re-exports & target backend helpers
│       ├── error.rs                 # MediaError
│       ├── filter.rs                # Spotify-only MPRIS / SMTC filters
│       ├── adapter.rs               # MediaEventEmitter, MonotonicClock, MediaSessionAdapter
│       ├── linux_mapping.rs         # Cross-platform MPRIS metadata/status normalization
│       ├── linux.rs                 # Linux MPRIS D-Bus observer (`zbus`, cfg-gated)
│       ├── windows_mapping.rs       # Cross-platform SMTC metadata/timeline normalization
│       └── windows.rs               # Windows SMTC observer (`windows`, cfg-gated)
├── .github/workflows/ci.yml         # Cross-platform Rust & macOS Swift CI (dev branch only)
├── Resources/
│   ├── AppIcon.icns                 # High-resolution macOS application icon bundle
│   └── AppIcon.png                  # Documentation icon preview
├── Screenshots/                     # Optimized visualizer captures, UI states & Touch Bar GIF
├── Sources/
│   └── Lyricora/
│       ├── App/
│       │   ├── LyricoraApp.swift    # MenuBarExtra & NSApplication lifecycle
│       │   └── WindowManager.swift  # Floating NSWindow controller & animated resizing
│       ├── Models/
│       │   ├── PlaybackState.swift  # Foundation-only Track & PlaybackStatus
│       │   ├── UIModes.swift        # ViewMode & macOS-gated TouchBarLyricsMode
│       │   └── LyricModels.swift    # LyricWord, LyricLine, LyricsPayload (delegates to core)
│       ├── Services/
│       │   ├── ServiceProtocols.swift # PlaybackSource & LyricsProviding protocols
│       │   ├── CoreBridge.swift     # Lazy UniFFI bridge & cache directory wiring
│       │   ├── SpotifyObserver.swift# Distributed notification listener & core event bridge
│       │   ├── LyricsService.swift  # Observable wrapper delegating to lyricora-core
│       │   ├── TouchBarService.swift# Touch Bar integration & DFR system tray
│       │   └── SleepPreventerService.swift # IOKit power management assertions
│       ├── Rendering/
│       │   └── KaraokeTextRenderer.swift # TextRenderer & unified KaraokeWordText
│       └── Views/
│           ├── AmbientBackdropView.swift # Dynamic palette extractor & blurred mesh canvas
│           ├── LyricsView.swift     # Auto-scrolling lyrics stream & karaoke renderer
│           ├── MiniHUDView.swift    # Compact floating pill HUD with hover controls
│           ├── AmbientCanvasView.swift   # Fullscreen visualizer with breathing artwork
│           ├── TouchBarLyricsView.swift  # Touch Bar rendering views
│           ├── WindowDragHandle.swift    # Custom interactive drag views
│           └── ContentView.swift    # Master window host with mode switching
└── Tests/                           # (dev branch only)
    └── LyricoraTests/
        └── LyricoraTests.swift      # Parsing, interpolation, RTL, & protocol tests
```

---

## 🛠️ Credits & Attribution

- **Made by [r1hix](https://github.com/r1hix)**
- Lyrics powered by [LRCLIB](https://lrclib.net/)
- Audio integration via Spotify macOS AppleScript & Distributed Notifications
