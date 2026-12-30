# Phase 4 Step 0 Feasibility Spike: Slint vs iced

Temporary spike binaries to evaluate **Slint 1.19** and **iced 0.14** against the Phase 4 overlay requirements in [docs/CROSS_PLATFORM_RUST_SPEC.md](../docs/CROSS_PLATFORM_RUST_SPEC.md).

## Running on Linux (Kali VM / Ubuntu)

Install system build dependencies if missing (Debian/Kali/Ubuntu):
```bash
sudo apt update && sudo apt install -y \
  build-essential pkg-config cmake \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
  libfontconfig1-dev libfreetype6-dev libgl1-mesa-dev libegl1-mesa-dev
```

Run both spikes from the repo root:
```bash
# 1. Slint 1.19 (winit + femtovg / software fallback)
cargo run --manifest-path spikes/slint-overlay/Cargo.toml

# 2. iced 0.14 (wgpu / tiny-skia fallback)
cargo run --manifest-path spikes/iced-overlay/Cargo.toml
# Optional: test native blur window flag on iced
cargo run --manifest-path spikes/iced-overlay/Cargo.toml -- --blur
```

> **Tip for VMs without 3D acceleration**:
> - For Slint, if OpenGL fails in a VM, try `SLINT_BACKEND=winit-software cargo run --manifest-path spikes/slint-overlay/Cargo.toml`.
> - For iced, if `wgpu` fails in a VM, try `ICED_BACKEND=tiny-skia cargo run --manifest-path spikes/iced-overlay/Cargo.toml`.

## Verification Checklist

Record pass / partial / fail for each toolkit on your target environment (e.g. Kali Xfce X11, Ubuntu Wayland, Windows 11):

| Check | Slint 1.19 | iced 0.14 |
|---|---|---|
| Frameless window (no OS titlebar/border) | | |
| Transparent outer corners around rounded pill | | |
| Always-on-top (`Top: ON` / `Top: OFF` toggle) | | |
| Drag handle moves window smoothly | | |
| Click-through (`Click-through 5s` lets clicks pass to window behind, then restores) | | |
| Backdrop blur (`Blur: Native` / `--blur`) vs pre-blurred gradient fallback | | |
| Clean startup in VM (software fallback if needed) | | |

## Key License & Architecture Notes (Pre-Benchmark)

- **License**:
  - `iced 0.14.0`: **MIT** (matches Lyricora's MIT license cleanly for Phase 5 `cargo deny`).
  - `slint 1.19.1`: **GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0** (Royalty-free 2.0 requires Slint attribution badge in UI or GPLv3 copyleft).
- **Window API Ergonomics**:
  - `iced 0.14`: first-class `decorations`, `transparent`, `blur`, `level`, `window::drag`, `window::set_level`, `window::enable_mouse_passthrough` / `disable_mouse_passthrough` with no unstable feature flags.
  - `slint 1.19`: native `no-frame`, `always-on-top`, `background: transparent`; requires `unstable-winit-030` feature (`WinitWindowAccessor`) for `drag_window`, `set_blur`, and `set_cursor_hittest`.
