use std::time::Duration;

use slint::winit_030::{winit::window::WindowLevel, WinitWindowAccessor};
use slint::{ComponentHandle, Timer};

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = OverlaySpike::new()?;

    // Ensure transparency and topmost level are applied to the underlying winit window.
    app.window().with_winit_window(|win| {
        win.set_transparent(true);
        win.set_window_level(WindowLevel::AlwaysOnTop);
    });

    {
        let weak = app.as_weak();
        app.on_start_drag(move || {
            if let Some(app) = weak.upgrade() {
                app.window().with_winit_window(|win| {
                    if let Err(err) = win.drag_window() {
                        eprintln!("[slint-spike] drag_window failed: {err}");
                    }
                });
            }
        });
    }

    {
        let weak = app.as_weak();
        app.on_toggle_topmost(move || {
            if let Some(app) = weak.upgrade() {
                let next = !app.get_topmost();
                app.set_topmost(next);
                app.window().with_winit_window(|win| {
                    win.set_window_level(if next {
                        WindowLevel::AlwaysOnTop
                    } else {
                        WindowLevel::Normal
                    });
                });
                app.set_status_text(
                    if next {
                        "Always-on-top enabled via Slint + winit"
                    } else {
                        "Always-on-top disabled (Normal level)"
                    }
                    .into(),
                );
            }
        });
    }

    {
        let weak = app.as_weak();
        app.on_toggle_blur(move || {
            if let Some(app) = weak.upgrade() {
                let next = !app.get_native_blur();
                app.set_native_blur(next);
                app.window().with_winit_window(|win| {
                    win.set_blur(next);
                });
                app.set_status_text(
                    if next {
                        "Requested winit set_blur(true) (compositor-dependent)"
                    } else {
                        "Using pre-blurred gradient fallback"
                    }
                    .into(),
                );
            }
        });
    }

    {
        let weak = app.as_weak();
        app.on_trigger_click_through(move || {
            if let Some(app) = weak.upgrade() {
                if app.get_click_through() {
                    return;
                }
                let mut applied = false;
                app.window().with_winit_window(|win| match win.set_cursor_hittest(false) {
                    Ok(()) => applied = true,
                    Err(err) => eprintln!("[slint-spike] set_cursor_hittest(false) unsupported: {err}"),
                });

                if !applied {
                    app.set_status_text("Click-through unsupported on this platform/compositor".into());
                    return;
                }

                app.set_click_through(true);
                let restore_weak = weak.clone();
                Timer::single_shot(Duration::from_secs(5), move || {
                    if let Some(app) = restore_weak.upgrade() {
                        app.window().with_winit_window(|win| {
                            let _ = win.set_cursor_hittest(true);
                        });
                        app.set_click_through(false);
                        app.set_status_text("Click-through restored after 5s".into());
                    }
                });
            }
        });
    }

    {
        app.on_quit_app(|| {
            let _ = slint::quit_event_loop();
        });
    }

    app.run()?;
    Ok(())
}
