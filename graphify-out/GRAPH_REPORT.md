# Graph Report - lyrics-app  (2026-12-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 560 nodes · 1215 edges · 28 communities (14 shown, 14 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 67 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4c6b7286`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- LyricsPayload
- SpotifyObserver
- WindowManager
- lyrics.rs
- SwiftUI
- LyricsService
- TouchBarService
- LyricoraTests
- LyricsView
- cache.rs
- LyricLine
- artwork.rs
- lrc.rs
- KaraokeWordText
- build_app.sh
- Package.swift
- lyricora-core
- NSEvent
- CGSize
- Double
- Int
- Notification
- NSImage
- NSTouchBar
- ViewMode
- Void
- TimeInterval
- TouchBarLyricsMode

## God Nodes (most connected - your core abstractions)
1. `SpotifyObserver` - 34 edges
2. `LyricsService` - 28 edges
3. `LyricsPayload` - 26 edges
4. `TouchBarService` - 25 edges
5. `LyricLine` - 23 edges
6. `LyricsClient` - 22 edges
7. `WindowManager` - 21 edges
8. `AmbientCanvasView` - 20 edges
9. `LyricsView` - 20 edges
10. `Track` - 19 edges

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

## Communities (28 total, 14 thin omitted)

### Community 0 - "LyricsPayload"
Cohesion: 0.05
Nodes (50): core_facade_handles_playback_events_without_host_runtime(), LyricoraCore, Arc, Option, Result, Self, String, CoreError (+42 more)

### Community 1 - "SpotifyObserver"
Cohesion: 0.07
Nodes (31): Any, Notification, NSImage, .menuBarContent, SpotifyObserver, .isPlaying, Bool, String (+23 more)

### Community 2 - "WindowManager"
Cohesion: 0.06
Nodes (25): IOPMAssertionID, NSApplication, NSApplicationDelegate, NSEvent, NSObject, NSRect, NSWindow, NSWindowDelegate (+17 more)

### Community 3 - "lyrics.rs"
Cohesion: 0.11
Nodes (38): atomic, ActiveRequest, bracket_regex(), clean_title_for_search(), deduplicates_concurrent_requests_for_same_key(), DEFAULT_LRCLIB_BASE_URL, DEFAULT_MAX_RETRIES, DEFAULT_REQUEST_TIMEOUT (+30 more)

### Community 4 - "SwiftUI"
Cohesion: 0.06
Nodes (25): App, AppKit, Combine, Content, Context, Foundation, IOKit.pwr_mgt, NSView (+17 more)

### Community 5 - "LyricsService"
Cohesion: 0.08
Nodes (27): AnyObject, Codable, Double, Hashable, Int, LyricLine, LyricsPayload, LyricWord (+19 more)

### Community 6 - "TouchBarService"
Cohesion: 0.08
Nodes (26): CaseIterable, CGSize, Identifiable, NSCustomTouchBarItem, NSTouchBar, NSTouchBarDelegate, NSTouchBarItem, TouchBarLyricsMode (+18 more)

### Community 7 - "LyricoraTests"
Cohesion: 0.10
Nodes (19): CGPoint, Date, Lyricora, AmbientBackdropView, .body, AmbientTimeTracker, ColorExtractor, DynamicPalette (+11 more)

### Community 8 - "LyricsView"
Cohesion: 0.12
Nodes (23): CGRect, Layout, ProposedViewSize, FlowLayout, LyricLineRow, .body, .timeIndicator, LyricsView (+15 more)

### Community 9 - "cache.rs"
Cohesion: 0.15
Nodes (20): CacheEntry, caches_negative_entries_for_1_hour(), caches_positive_entries_for_30_days_across_reopen(), LyricsCache, NEGATIVE_TTL_SECS, POSITIVE_TTL_SECS, HashMap, Mutex (+12 more)

### Community 10 - "LyricLine"
Cohesion: 0.17
Nodes (15): Equatable, Sendable, LyricLine, .isRTL, LyricsPayload, .isRTL, LyricWord, .isRTL (+7 more)

### Community 11 - "artwork.rs"
Cohesion: 0.16
Nodes (19): ArtworkClient, ArtworkClientConfig, DEFAULT_ITUNES_BASE_URL, falls_back_to_itunes_and_upscales_resolution(), ITunesItem, ITunesResponse, prefers_player_provided_artwork_url(), returns_none_when_itunes_returns_empty_results() (+11 more)

### Community 12 - "lrc.rs"
Cohesion: 0.19
Nodes (21): clean_display_lyric(), handles_empty_word_tag_fallback_to_standard_interpolation(), handles_unicode_rtl_word_weights(), is_metadata_line(), line_time_regex(), parse_lrc_content(), parse_lrc_str(), parse_plain_lyrics() (+13 more)

### Community 13 - "KaraokeWordText"
Cohesion: 0.26
Nodes (10): Font, KaraokeWordRenderer, KaraokeWordText, .body, Bool, Color, Double, GraphicsContext (+2 more)

## Knowledge Gaps
- **42 isolated node(s):** `.isPlaying`, `.currentMode`, `.isRTL`, `.isRTL`, `.isRightToLeft` (+37 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 138 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `LyricsService` connect `LyricsService` to `SpotifyObserver`, `SwiftUI`, `TouchBarService`, `LyricoraTests`, `LyricsView`, `LyricLine`?**
  _High betweenness centrality (0.289) - this node is a cross-community bridge._
- **Why does `LyricLine` connect `LyricLine` to `LyricsView`, `LyricsService`, `TouchBarService`, `LyricoraTests`?**
  _High betweenness centrality (0.165) - this node is a cross-community bridge._
- **Why does `LyricsPayload` connect `LyricsPayload` to `cache.rs`, `lyrics.rs`, `lrc.rs`?**
  _High betweenness centrality (0.150) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `LyricsService` (e.g. with `.testCoreProtocolConformances()` and `.testEnhancedWordLRCParser()`) actually correct?**
  _`LyricsService` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Are the 3 inferred relationships involving `LyricLine` (e.g. with `.isRTL` and `.parseLRCContent()`) actually correct?**
  _`LyricLine` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `.isPlaying`, `.currentMode`, `.isRTL` to the rest of the system?**
  _42 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `LyricsPayload` be split into smaller, more focused modules?**
  _Cohesion score 0.053946053946053944 - nodes in this community are weakly interconnected._