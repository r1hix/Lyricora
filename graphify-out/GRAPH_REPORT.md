# Graph Report - lyrics-app  (2026-12-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 761 nodes · 1644 edges · 44 communities (21 shown, 23 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 70 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ed7ea1c7`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- lyrics.rs
- SpotifyObserver
- LyricLine
- windows_mapping.rs
- TouchBarService
- adapter.rs
- linux_mapping.rs
- LyricsView
- cache.rs
- AmbientBackdropView
- sync.rs
- artwork.rs
- lrc.rs
- SwiftUI
- WindowDragHandle
- KaraokeWordText
- SleepPreventerService
- PlaybackStatus
- AmbientCanvasView.swift
- ServiceProtocols.swift
- LyricoraApp
- build_app.sh script
- Package.swift
- lyricora-core
- LyricsPayload
- LyricWord
- NSEvent
- Double
- Int
- CGSize
- Double
- Int
- String
- Notification
- NSImage
- String
- URL
- Bool
- NSTouchBar
- String
- TimeInterval
- ViewMode
- Void

## God Nodes (most connected - your core abstractions)
1. `SpotifyObserver` - 34 edges
2. `LyricsPayload` - 26 edges
3. `LyricLine` - 25 edges
4. `TouchBarService` - 25 edges
5. `LyricsService` - 22 edges
6. `LyricsClient` - 22 edges
7. `WindowManager` - 21 edges
8. `AmbientCanvasView` - 20 edges
9. `LyricsView` - 20 edges
10. `LyricWord` - 18 edges

## Surprising Connections (you probably didn't know these)
- `.body` --calls--> `WindowDragHandle`  [INFERRED]
  Sources/Lyricora/Views/AmbientCanvasView.swift → Sources/Lyricora/Views/WindowDragHandle.swift
- `.headerView` --calls--> `WindowDragHandle`  [INFERRED]
  Sources/Lyricora/Views/ContentView.swift → Sources/Lyricora/Views/WindowDragHandle.swift
- `.body` --calls--> `WindowDragHandle`  [INFERRED]
  Sources/Lyricora/Views/MiniHUDView.swift → Sources/Lyricora/Views/WindowDragHandle.swift
- `.body` --calls--> `KaraokeWordText`  [INFERRED]
  Sources/Lyricora/Views/AmbientCanvasView.swift → Sources/Lyricora/Rendering/KaraokeTextRenderer.swift
- `.body` --calls--> `KaraokeWordText`  [INFERRED]
  Sources/Lyricora/Views/LyricsView.swift → Sources/Lyricora/Rendering/KaraokeTextRenderer.swift

## Import Cycles
- None detected.

## Communities (44 total, 23 thin omitted)

### Community 0 - "lyrics.rs"
Cohesion: 0.05
Nodes (63): atomic, core_facade_handles_playback_events_without_host_runtime(), LyricoraCore, Arc, Option, Result, Self, String (+55 more)

### Community 1 - "SpotifyObserver"
Cohesion: 0.05
Nodes (38): Any, Lyricora, LyricsProviding, Notification, NSImage, PlaybackSource, .menuBarContent, TimeInterval (+30 more)

### Community 2 - "LyricLine"
Cohesion: 0.06
Nodes (42): CaseIterable, CGSize, Double, Equatable, Hashable, Identifiable, Int, LyricoraCore (+34 more)

### Community 3 - "windows_mapping.rs"
Cohesion: 0.05
Nodes (50): control, IntoIterator, Item, mediaerror, MediaEventEmitter, MonotonicClock, is_spotify_mpris_bus_name(), is_spotify_smtc_app_id() (+42 more)

### Community 4 - "TouchBarService"
Cohesion: 0.05
Nodes (34): Bool, NSApplication, NSApplicationDelegate, NSCustomTouchBarItem, NSEvent, NSObject, NSRect, NSTouchBar (+26 more)

### Community 5 - "adapter.rs"
Cohesion: 0.09
Nodes (32): A, CorePlaybackState, Instant, FakeClock, incremental_emitters_suppress_duplicates_and_always_emit_seek(), MediaEventEmitter<O>, MediaSessionAdapter, mock_adapter_drives_full_lifecycle_into_core_state() (+24 more)

### Community 6 - "linux_mapping.rs"
Cohesion: 0.06
Nodes (40): Connection, DBusProxy, error, fdo, HashMap, OwnedVariant, MediaError, String (+32 more)

### Community 7 - "LyricsView"
Cohesion: 0.12
Nodes (24): CGRect, Layout, ProposedViewSize, .fullOverlayView, FlowLayout, LyricLineRow, .body, .timeIndicator (+16 more)

### Community 8 - "cache.rs"
Cohesion: 0.14
Nodes (21): CacheEntry, caches_negative_entries_for_1_hour(), caches_positive_entries_for_30_days_across_reopen(), LyricsCache, NEGATIVE_TTL_SECS, POSITIVE_TTL_SECS, HashMap, Mutex (+13 more)

### Community 9 - "AmbientBackdropView"
Cohesion: 0.16
Nodes (15): CGPoint, Date, AmbientBackdropView, .body, AmbientTimeTracker, ColorExtractor, DynamicPalette, RGBColor (+7 more)

### Community 10 - "sync.rs"
Cohesion: 0.13
Nodes (21): LyricLine, Vec, SurroundingLines, active_line(), active_line_index(), active_line_index_usize(), active_word_index(), interpolated_position() (+13 more)

### Community 11 - "artwork.rs"
Cohesion: 0.16
Nodes (19): ArtworkClient, ArtworkClientConfig, DEFAULT_ITUNES_BASE_URL, falls_back_to_itunes_and_upscales_resolution(), ITunesItem, ITunesResponse, prefers_player_provided_artwork_url(), returns_none_when_itunes_returns_empty_results() (+11 more)

### Community 12 - "lrc.rs"
Cohesion: 0.19
Nodes (21): clean_display_lyric(), handles_empty_word_tag_fallback_to_standard_interpolation(), handles_unicode_rtl_word_weights(), is_metadata_line(), line_time_regex(), parse_lrc_content(), parse_lrc_str(), parse_plain_lyrics() (+13 more)

### Community 13 - "SwiftUI"
Cohesion: 0.16
Nodes (7): AppKit, Combine, Foundation, IOKit.pwr_mgt, Observation, QuartzCore, SwiftUI

### Community 14 - "WindowDragHandle"
Cohesion: 0.19
Nodes (8): Context, NSView, NSViewRepresentable, DragNSView, NSEvent, WindowDragHandle, WindowDragPill, .body

### Community 15 - "KaraokeWordText"
Cohesion: 0.26
Nodes (10): Font, KaraokeWordRenderer, KaraokeWordText, .body, Bool, Color, Double, GraphicsContext (+2 more)

### Community 16 - "SleepPreventerService"
Cohesion: 0.31
Nodes (4): IOPMAssertionID, SleepPreventerService, .isScreenAwakeEnabled, Bool

### Community 17 - "PlaybackStatus"
Cohesion: 0.25
Nodes (8): Codable, PlaybackStatus, .isPlaying, paused, playing, stopped, unknown, Bool

### Community 18 - "AmbientCanvasView.swift"
Cohesion: 0.36
Nodes (5): Content, AnyTransition, BlurTransitionModifier, CGFloat, ViewModifier

### Community 19 - "ServiceProtocols.swift"
Cohesion: 0.33
Nodes (4): AnyObject, LyricsProviding, PlaybackSource, TimeInterval

### Community 20 - "LyricoraApp"
Cohesion: 0.33
Nodes (5): App, Scene, LyricoraApp, .body, View

## Knowledge Gaps
- **47 isolated node(s):** `DEFAULT_LRCLIB_BASE_URL`, `DEFAULT_MAX_RETRIES`, `Lyricora`, `XCTest`, `.isPlaying` (+42 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 205 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SpotifyObserver` connect `SpotifyObserver` to `LyricLine`, `SwiftUI`, `LyricsView`?**
  _High betweenness centrality (0.032) - this node is a cross-community bridge._
- **Why does `.body` connect `SpotifyObserver` to `LyricsView`, `AmbientBackdropView`, `WindowDragHandle`, `KaraokeWordText`, `AmbientCanvasView.swift`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **Why does `TouchBarLyricsView` connect `SpotifyObserver` to `LyricLine`, `TouchBarService`, `SwiftUI`, `LyricsView`?**
  _High betweenness centrality (0.022) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `LyricsService` (e.g. with `.testCoreProtocolConformances()` and `.testEnhancedWordLRCParser()`) actually correct?**
  _`LyricsService` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `DEFAULT_LRCLIB_BASE_URL`, `DEFAULT_MAX_RETRIES`, `Lyricora` to the rest of the system?**
  _47 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `lyrics.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.053534660260809885 - nodes in this community are weakly interconnected._
- **Should `SpotifyObserver` be split into smaller, more focused modules?**
  _Cohesion score 0.05063291139240506 - nodes in this community are weakly interconnected._