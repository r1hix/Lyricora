# Graph Report - lyrics-app  (2026-12-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 361 nodes · 741 edges · 25 communities (12 shown, 13 thin omitted)
- Extraction: 91% EXTRACTED · 9% INFERRED · 0% AMBIGUOUS · INFERRED: 64 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `690b435d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SpotifyObserver
- Track
- WindowManager
- SwiftUI
- LyricsService
- LyricsView
- LyricLine
- AmbientBackdropView
- AmbientCanvasView
- TouchBarService
- KaraokeWordText
- SleepPreventerService
- build_app.sh
- Package.swift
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
3. `TouchBarService` - 25 edges
4. `LyricLine` - 23 edges
5. `WindowManager` - 21 edges
6. `LyricsView` - 20 edges
7. `AmbientCanvasView` - 20 edges
8. `Track` - 19 edges
9. `ViewMode` - 15 edges
10. `LyricoraTests` - 15 edges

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

## Communities (25 total, 13 thin omitted)

### Community 0 - "SpotifyObserver"
Cohesion: 0.07
Nodes (28): Notification, NSEvent, NSImage, .menuBarContent, SpotifyObserver, .isPlaying, Bool, String (+20 more)

### Community 1 - "Track"
Cohesion: 0.07
Nodes (31): AnyObject, CaseIterable, CGSize, Foundation, PlaybackStatus, .isPlaying, paused, playing (+23 more)

### Community 2 - "WindowManager"
Cohesion: 0.09
Nodes (19): NSApplication, NSApplicationDelegate, NSObject, NSRect, NSWindow, NSWindowDelegate, AppDelegate, Bool (+11 more)

### Community 3 - "SwiftUI"
Cohesion: 0.08
Nodes (18): App, AppKit, Combine, Context, NSView, NSViewRepresentable, Observation, QuartzCore (+10 more)

### Community 4 - "LyricsService"
Cohesion: 0.11
Nodes (15): Codable, Double, Int, LyricLine, Lyricora, LyricsPayload, LyricWord, LRCLIBResponse (+7 more)

### Community 5 - "LyricsView"
Cohesion: 0.12
Nodes (23): CGRect, Layout, ProposedViewSize, FlowLayout, LyricLineRow, .body, .timeIndicator, LyricsView (+15 more)

### Community 6 - "LyricLine"
Cohesion: 0.16
Nodes (17): Equatable, Hashable, Identifiable, Sendable, LyricLine, .isRTL, LyricsPayload, .isRTL (+9 more)

### Community 7 - "AmbientBackdropView"
Cohesion: 0.16
Nodes (15): CGPoint, Date, AmbientBackdropView, .body, AmbientTimeTracker, ColorExtractor, DynamicPalette, RGBColor (+7 more)

### Community 8 - "AmbientCanvasView"
Cohesion: 0.14
Nodes (13): Any, Content, AmbientCanvasView, .body, AnyTransition, BlurTransitionModifier, Bool, CGFloat (+5 more)

### Community 9 - "TouchBarService"
Cohesion: 0.17
Nodes (7): NSCustomTouchBarItem, NSTouchBar, NSTouchBarDelegate, NSTouchBarItem, Bool, TouchBarService, .mode

### Community 10 - "KaraokeWordText"
Cohesion: 0.26
Nodes (10): Font, KaraokeWordRenderer, KaraokeWordText, .body, Bool, Color, Double, GraphicsContext (+2 more)

### Community 11 - "SleepPreventerService"
Cohesion: 0.27
Nodes (5): IOKit.pwr_mgt, IOPMAssertionID, SleepPreventerService, .isScreenAwakeEnabled, Bool

## Knowledge Gaps
- **36 isolated node(s):** `.isPlaying`, `.currentMode`, `.isPlaying`, `paused`, `playing` (+31 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 106 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SpotifyObserver` connect `SpotifyObserver` to `AmbientCanvasView`, `Track`, `SwiftUI`, `LyricsView`?**
  _High betweenness centrality (0.159) - this node is a cross-community bridge._
- **Why does `.body` connect `AmbientCanvasView` to `SpotifyObserver`, `SwiftUI`, `LyricsView`, `AmbientBackdropView`, `KaraokeWordText`?**
  _High betweenness centrality (0.104) - this node is a cross-community bridge._
- **Why does `LyricsService` connect `LyricsService` to `SpotifyObserver`, `Track`, `SwiftUI`, `LyricsView`, `AmbientCanvasView`?**
  _High betweenness centrality (0.101) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `LyricsService` (e.g. with `.testCoreProtocolConformances()` and `.testEnhancedWordLRCParser()`) actually correct?**
  _`LyricsService` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Are the 3 inferred relationships involving `LyricLine` (e.g. with `.isRTL` and `.parseLRCContent()`) actually correct?**
  _`LyricLine` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `.isPlaying`, `.currentMode`, `.isPlaying` to the rest of the system?**
  _36 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SpotifyObserver` be split into smaller, more focused modules?**
  _Cohesion score 0.07428571428571429 - nodes in this community are weakly interconnected._