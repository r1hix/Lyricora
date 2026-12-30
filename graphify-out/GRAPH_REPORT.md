# Graph Report - lyrics-app  (2026-12-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 588 nodes · 1260 edges · 49 communities (24 shown, 25 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 64 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3a17f828`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SpotifyObserver
- LyricLine
- TouchBarService
- lyrics.rs
- LyricsView
- cache.rs
- AmbientBackdropView
- artwork.rs
- LyricsService
- AmbientCanvasView
- lrc.rs
- sync.rs
- PlaybackSnapshot
- LyricsClient
- models.rs
- CoreError
- KaraokeWordText
- SwiftUI
- WindowDragHandle
- LyricsPayload
- SleepPreventerService
- PlaybackStatus
- ServiceProtocols.swift
- LyricoraApp
- Foundation
- build_app.sh script
- WindowDragHandle.swift
- Package.swift
- LyricsPayload
- LyricWord
- lyricora-core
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
8. `LyricsView` - 20 edges
9. `AmbientCanvasView` - 20 edges
10. `LyricWord` - 18 edges

## Surprising Connections (you probably didn't know these)
- `.body` --calls--> `KaraokeWordText`  [INFERRED]
  Sources/Lyricora/Views/AmbientCanvasView.swift → Sources/Lyricora/Rendering/KaraokeTextRenderer.swift
- `.body` --calls--> `KaraokeWordText`  [INFERRED]
  Sources/Lyricora/Views/LyricsView.swift → Sources/Lyricora/Rendering/KaraokeTextRenderer.swift
- `.body` --calls--> `KaraokeWordText`  [INFERRED]
  Sources/Lyricora/Views/MiniHUDView.swift → Sources/Lyricora/Rendering/KaraokeTextRenderer.swift
- `.centerLyricsView` --calls--> `KaraokeWordText`  [INFERRED]
  Sources/Lyricora/Views/TouchBarLyricsView.swift → Sources/Lyricora/Rendering/KaraokeTextRenderer.swift
- `.body` --calls--> `WindowDragHandle`  [INFERRED]
  Sources/Lyricora/Views/AmbientCanvasView.swift → Sources/Lyricora/Views/WindowDragHandle.swift

## Import Cycles
- None detected.

## Communities (49 total, 25 thin omitted)

### Community 0 - "SpotifyObserver"
Cohesion: 0.06
Nodes (29): LyricoraCore, Notification, NSEvent, NSImage, PlaybackSource, .menuBarContent, CoreBridge, TimeInterval (+21 more)

### Community 1 - "LyricLine"
Cohesion: 0.07
Nodes (39): CaseIterable, CGSize, Double, Equatable, Hashable, Identifiable, Int, LyricoraCoreBindings (+31 more)

### Community 2 - "TouchBarService"
Cohesion: 0.06
Nodes (27): Bool, NSApplication, NSApplicationDelegate, NSCustomTouchBarItem, NSObject, NSRect, NSTouchBar, NSTouchBarDelegate (+19 more)

### Community 3 - "lyrics.rs"
Cohesion: 0.14
Nodes (28): atomic, bracket_regex(), clean_title_for_search(), deduplicates_concurrent_requests_for_same_key(), DEFAULT_LRCLIB_BASE_URL, DEFAULT_MAX_RETRIES, DEFAULT_REQUEST_TIMEOUT, DEFAULT_RETRY_BACKOFF (+20 more)

### Community 4 - "LyricsView"
Cohesion: 0.12
Nodes (23): CGRect, Layout, ProposedViewSize, FlowLayout, LyricLineRow, .body, .timeIndicator, LyricsView (+15 more)

### Community 5 - "cache.rs"
Cohesion: 0.14
Nodes (21): CacheEntry, caches_negative_entries_for_1_hour(), caches_positive_entries_for_30_days_across_reopen(), LyricsCache, NEGATIVE_TTL_SECS, POSITIVE_TTL_SECS, HashMap, Mutex (+13 more)

### Community 6 - "AmbientBackdropView"
Cohesion: 0.17
Nodes (15): CGPoint, Date, AmbientBackdropView, .body, AmbientTimeTracker, ColorExtractor, DynamicPalette, RGBColor (+7 more)

### Community 7 - "artwork.rs"
Cohesion: 0.16
Nodes (19): ArtworkClient, ArtworkClientConfig, DEFAULT_ITUNES_BASE_URL, falls_back_to_itunes_and_upscales_resolution(), ITunesItem, ITunesResponse, prefers_player_provided_artwork_url(), returns_none_when_itunes_returns_empty_results() (+11 more)

### Community 8 - "LyricsService"
Cohesion: 0.11
Nodes (12): Lyricora, LyricsProviding, LyricsService, Bool, TimeInterval, Bool, TouchBarLyricsView, .body (+4 more)

### Community 9 - "AmbientCanvasView"
Cohesion: 0.15
Nodes (13): Any, Content, AmbientCanvasView, .body, AnyTransition, BlurTransitionModifier, Bool, CGFloat (+5 more)

### Community 10 - "lrc.rs"
Cohesion: 0.19
Nodes (21): clean_display_lyric(), handles_empty_word_tag_fallback_to_standard_interpolation(), handles_unicode_rtl_word_weights(), is_metadata_line(), line_time_regex(), parse_lrc_content(), parse_lrc_str(), parse_plain_lyrics() (+13 more)

### Community 11 - "sync.rs"
Cohesion: 0.14
Nodes (15): LyricLine, LyricWord, Vec, SurroundingLines, active_word_index(), is_common_symbol_or_punct(), is_right_to_left(), is_right_to_left_str() (+7 more)

### Community 12 - "PlaybackSnapshot"
Cohesion: 0.15
Nodes (13): PlaybackEvent, PlaybackSnapshot, PlaybackStatus, Option, CorePlaybackState, PlaybackObserver, processes_track_state_and_position_events(), Mutex (+5 more)

### Community 13 - "LyricsClient"
Cohesion: 0.30
Nodes (10): ActiveRequest, LrclibResponse, LyricsClient, parse_lrclib_response(), Client, Mutex, Option, Result (+2 more)

### Community 14 - "models.rs"
Cohesion: 0.22
Nodes (8): core_facade_handles_playback_events_without_host_runtime(), LyricoraCore, Arc, error, interpolated_position, oneshot, Runtime, super

### Community 15 - "CoreError"
Cohesion: 0.27
Nodes (7): Option, Result, Self, String, CoreError, String, Track

### Community 16 - "KaraokeWordText"
Cohesion: 0.26
Nodes (10): Font, KaraokeWordRenderer, KaraokeWordText, .body, Bool, Color, Double, GraphicsContext (+2 more)

### Community 17 - "SwiftUI"
Cohesion: 0.23
Nodes (5): AppKit, Combine, Observation, QuartzCore, SwiftUI

### Community 18 - "WindowDragHandle"
Cohesion: 0.27
Nodes (6): Context, NSView, NSViewRepresentable, DragNSView, NSEvent, WindowDragHandle

### Community 19 - "LyricsPayload"
Cohesion: 0.29
Nodes (7): LyricsPayload, Self, active_line_index(), active_line_index_usize(), Option, surrounding_lines(), surrounding_lines_skips_blanks_and_handles_bounds()

### Community 20 - "SleepPreventerService"
Cohesion: 0.36
Nodes (4): IOPMAssertionID, SleepPreventerService, .isScreenAwakeEnabled, Bool

### Community 21 - "PlaybackStatus"
Cohesion: 0.25
Nodes (8): Codable, PlaybackStatus, .isPlaying, paused, playing, stopped, unknown, Bool

### Community 22 - "ServiceProtocols.swift"
Cohesion: 0.33
Nodes (4): AnyObject, LyricsProviding, PlaybackSource, TimeInterval

### Community 23 - "LyricoraApp"
Cohesion: 0.33
Nodes (5): App, Scene, LyricoraApp, .body, View

## Knowledge Gaps
- **41 isolated node(s):** `.isPlaying`, `.currentMode`, `.isRTL`, `.isRTL`, `.isRTL` (+36 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 153 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SpotifyObserver` connect `SpotifyObserver` to `LyricLine`, `LyricsView`, `LyricsService`, `AmbientCanvasView`, `SwiftUI`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Why does `.body` connect `AmbientCanvasView` to `SpotifyObserver`, `TouchBarService`, `LyricsView`, `AmbientBackdropView`, `KaraokeWordText`, `WindowDragHandle`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Why does `TouchBarLyricsView` connect `LyricsService` to `SpotifyObserver`, `LyricLine`, `TouchBarService`, `LyricsView`, `SwiftUI`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `LyricsService` (e.g. with `.testCoreProtocolConformances()` and `.testEnhancedWordLRCParser()`) actually correct?**
  _`LyricsService` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `.isPlaying`, `.currentMode`, `.isRTL` to the rest of the system?**
  _41 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SpotifyObserver` be split into smaller, more focused modules?**
  _Cohesion score 0.06246799795186892 - nodes in this community are weakly interconnected._
- **Should `LyricLine` be split into smaller, more focused modules?**
  _Cohesion score 0.06666666666666667 - nodes in this community are weakly interconnected._