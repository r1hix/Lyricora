# Agent Instructions: Lyricora

This document defines the repository structure, branch roles, path boundaries, and development workflows for AI agents working on **Lyricora**.

---

## 1. Project Overview
- **Name**: Lyricora
- **Platform**: macOS 14.0+ (Apple Silicon & Intel)
- **Frameworks**: SwiftUI, AppKit, Observation, Rust (`lyricora-core` via UniFFI)
- **Core Functionality**: Dynamic desktop lyrics overlay (Mini HUD, Full Overlay, Ambient Canvas) and native macOS Touch Bar integration with Spotify sync.
- **App Bundle Builder**: `./build_app.sh` (produces `./build/Lyricora.app`)

---

## 2. Branch Architecture & Roles

This repository maintains a strict two-branch separation of concerns:

### `master` Branch (Production / End-User Release)
- **Purpose**: Clean, lightweight release branch containing **only** files required to build and run the end-user application.
- **Allowed Paths**:
  - `Sources/` — Core Swift application source code.
  - `core/` — Rust `lyricora-core` library and `core/build_xcframework.sh` (required by `build_app.sh` to generate gitignored `bindings/`).
  - `Resources/` — Application icon (`AppIcon.icns`) and bundle assets.
  - `build_app.sh` — App bundle packaging script (requires `cargo` and regenerates `bindings/`).
  - `Package.swift` — Swift package manifest declaring the `lyricora_coreFFI` binary target, `LyricoraCoreBindings` bindings target, and `Lyricora` executable target (no test targets).
  - `.gitignore` — Release `.gitignore` that explicitly excludes developer-only and generated artifacts:
    - Excludes `Tests/`
    - Excludes `bindings/` and `core/target/`
    - Excludes `graphify-out/` and `.graphify*`
  - `README.md`, `LICENSE`, `AGENTS.md`
- **Forbidden Paths on `master`**:
  - `Tests/` (Never committed to `master`)
  - `bindings/` (Generated build output; never committed)
  - `graphify-out/` (Never committed to `master`)
  - `platform-media/` and `apps/` (Kept on `dev` only until Phase 5)
  - `.github/` (Cross-platform dev CI; kept on `dev` until Phase 5)
  - Test targets in `Package.swift`

### `dev` Branch (Active Development & Architecture)
- **Purpose**: All active development, testing, architectural analysis, and debugging.
- **Allowed Paths**:
  - All paths from `master` (`Sources/`, `core/`, `Resources/`, `build_app.sh`, etc.)
  - `platform-media/` — Standalone non-macOS playback observer crate (SMTC on Windows, MPRIS on Linux; kept on `dev` until Phase 5).
  - `.github/workflows/ci.yml` — Cross-platform GitHub Actions CI (`ubuntu-latest`, `windows-latest`, `macos-latest`).
  - `Tests/` — Unit test suite (`Tests/LyricoraTests/`).
  - `Package.swift` — Includes `lyricora_coreFFI`, `LyricoraCoreBindings`, `Lyricora`, and `LyricoraTests` targets.
  - `graphify-out/` — Architecture dependency graphs, community clusters, and reports:
    - `GRAPH_REPORT.md` — Architectural overview and module community analysis.
    - `graph.html` — Interactive visual architecture graph.
    - `graph.json` — Raw AST dependency graph data.
    - `manifest.json` — File-level symbol and import metadata.
    - `.graphify_labels.json` — Cluster labeling cache.
  - `.gitignore` — Configured to track core `graphify-out/` reports while ignoring:
    - `graphify-out/cache/`
    - `graphify-out/*.sig`
    - `graphify-out/.graphify_root`
    - `graphify-out/.graphify_analysis.json`
    - `graphify-out/20*/` (date backup directories)

### Feature Branch Naming
Always create feature branches from `dev` using the following convention:
- `feat/<scope>-<short-description>` — New features or cross-platform components (e.g., `feat/rust-core-scaffold`, `feat/macos-rust-core-bridge`).
- `fix/<scope>-<short-description>` — Bug fixes (e.g., `fix/touchbar-mode-refresh`).
- `refactor/<scope>-<short-description>` — Structural changes with no behavior change (e.g., `refactor/core-decoupling-protocols`).
- `docs/<short-description>` — Documentation or spec updates (e.g., `docs/rust-cross-platform-spec`).

Use lowercase kebab-case only. Do not commit directly to `master`.

---

## 3. Workflow & Contribution Rules

### Making Code Changes
1. **Always develop on `dev` (or a feature branch off `dev`) first**:
   - Implement features or bug fixes in `Sources/` (or `core/` / `apps/` for cross-platform work).
   - Follow [docs/CROSS_PLATFORM_RUST_SPEC.md](docs/CROSS_PLATFORM_RUST_SPEC.md) in phase order for cross-platform Rust migration work.
   - Update or add tests in `Tests/` (or `core/` via `cargo test`) if applicable.
   - Verify compilation using `./build_app.sh` or `swift build`.
2. **Recording Decisions & Defers**:
   - Whenever you make an architectural choice, pick between alternatives, or intentionally **defer** work/edge cases, log an entry in [docs/DECISIONS.md](docs/DECISIONS.md) before finishing your task.
   - For **Decisions**: include date, context, decision, and rejected alternatives.
   - For **Defers**: include date, what was deferred, why, and the trigger/phase to revisit it.
3. **Rebuilding Graphify Index** (after structural or multi-file changes):
   - Run the graphify workflow from project root:
     ```bash
     graphify extract . --code-only
     graphify cluster-only "$(pwd)"
     ```
   - Verify `graphify-out/` reports are updated and clean.
4. **Propagating Fixes to `master`**:
   - Switch to `master`: `git checkout master`
   - Only check out user-facing files from `dev`:
     ```bash
     git checkout dev -- Sources/ core/ Resources/ build_app.sh README.md AGENTS.md
     ```
   - Keep `master`'s release `Package.swift` (with `lyricora_coreFFI`, `LyricoraCoreBindings`, `Lyricora` — no `LyricoraTests`) and release `.gitignore` (explicitly excluding `Tests/`, `bindings/`, `core/target/`, and `graphify-out/`).
   - **Never** run a plain `git merge dev` into `master` (as this would pollute `master` with `Tests/`, `graphify-out/`, and conflicting package/gitignore settings).
   - Verify the build on `master` with `./build_app.sh`.
   - Commit and push to `origin/master`.
   - Switch back to `dev`: `git checkout dev`.

---

## 4. Key Project Conventions & Gotchas

- **Window Sizing & Positioning**:
  - Window frame management is centralized in `WindowManager.swift`.
  - In `transition(to:)`, changing modes must preserve on-screen bounds.
  - Ambient Mode (`.ambientCanvas`) centers the window within `NSScreen.visibleFrame` and saves the previous overlay frame to restore when returning to compact/overlay modes.
- **SwiftUI & AppKit Lifecycle**:
  - UI initialization (e.g. creating floating windows, presenting modal Touch Bars) must happen in or after `applicationDidFinishLaunching` (or via `DispatchQueue.main.async`).
  - Never trigger modal AppKit overlays or `NSHostingView` layouts synchronously inside `@Observable` / `@State` property initializers or `init()` methods, as this triggers `AttributeGraph` re-entrancy assertion crashes (`AG::precondition_failure`).
- **Touch Bar Service**:
  - `TouchBarService` uses `presentSystemModalTouchBar:placement:systemTrayItemIdentifier:` with a registered system tray item.
  - Keep `presentedModalTouchBar` separate from `currentTouchBar` (the window bar) so `makeTouchBar()` never clobbers the reference passed to `dismissSystemModalTouchBar:`.
  - When `mode` changes, `didSet` dismisses the modal bar, calls `DFRElementSetControlStripPresenceForIdentifier(false)` *before* removing the system tray item, and re-runs `updateTouchBarPresence`. In `.off` mode, reset `DFRSystemModalShowsCloseBoxWhenFrontMost(true)`, `NSApp.touchBar = nil`, and `window.touchBar = nil` so macOS restores its default Touch Bar.
- **Other**:
  - Use graphify data `graphify-out/` for architectural insights and improvements.