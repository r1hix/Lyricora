mod playback;
mod settings;
mod sleep;
mod state;
mod ui;

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iced::widget::operation::{self, RelativeOffset};
use iced::window::{self, Level};
use iced::{Color, Element, Size, Subscription, Task};
use lyricora_core::models::{LyricsPayload, PlaybackEvent};
use lyricora_core::LyricoraCore;
use lyricora_platform_media::{CorePlaybackState, MonotonicClock, SystemMonotonicClock};

use crate::playback::playback_subscription;
use crate::settings::{cache_dir, DesktopSettings, ViewMode};
use crate::sleep::SleepPreventer;
use crate::state::{demo_track_and_lyrics, DesktopAppState};
use crate::ui::full_overlay::lyrics_scroll_id;

fn main() -> iced::Result {
    let args: Vec<String> = std::env::args().collect();
    let demo_mode = args.iter().any(|a| a == "--demo");
    let blur_flag = args.iter().any(|a| a == "--blur");
    let full_flag = args.iter().any(|a| a == "--full");
    let mini_flag = args.iter().any(|a| a == "--mini");
    let ambient_flag = args.iter().any(|a| a == "--ambient");

    let mut persisted = DesktopSettings::load();
    if blur_flag {
        persisted.use_native_blur = true;
    }
    if ambient_flag {
        persisted.view_mode = ViewMode::AmbientCanvas;
    } else if full_flag {
        persisted.view_mode = ViewMode::FullOverlay;
    } else if mini_flag {
        persisted.view_mode = ViewMode::MiniHud;
    }

    let (init_w, init_h) = persisted.view_mode.window_size();
    let initial_level = if persisted.always_on_top {
        Level::AlwaysOnTop
    } else {
        Level::Normal
    };
    let initial_blur = persisted.use_native_blur;
    let initial_resizable = persisted.view_mode.is_resizable();

    iced::application(
        move || LyricoraDesktop::new(persisted.clone(), demo_mode),
        LyricoraDesktop::update,
        LyricoraDesktop::view,
    )
    .title("Lyricora")
    .subscription(LyricoraDesktop::subscription)
    .window(window::Settings {
        size: Size::new(init_w, init_h),
        decorations: false,
        transparent: true,
        blur: initial_blur,
        level: initial_level,
        resizable: initial_resizable,
        ..window::Settings::default()
    })
    .style(|_state, _theme| iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: Color::WHITE,
    })
    .run()
}

struct LyricoraDesktop {
    core: Option<Arc<LyricoraCore>>,
    playback_state: CorePlaybackState,
    clock: SystemMonotonicClock,
    sleep_preventer: SleepPreventer,
    settings: DesktopSettings,
    state: DesktopAppState,
}

#[derive(Debug, Clone)]
pub enum Message {
    Playback(PlaybackEvent),
    LyricsFetched {
        track_id: String,
        result: Result<LyricsPayload, String>,
    },
    Tick,
    StartDrag,
    SetViewMode(ViewMode),
    SeekDemo(f64),
    TogglePreventSleep,
    ToggleAlwaysOnTop,
    TriggerClickThrough,
    RestoreClickThrough,
    Quit,
}

impl LyricoraDesktop {
    fn new(settings: DesktopSettings, demo_mode: bool) -> (Self, Task<Message>) {
        let cache = cache_dir();
        let core = match LyricoraCore::new(cache.to_string_lossy().into_owned()) {
            Ok(c) => Some(Arc::new(c)),
            Err(err) => {
                eprintln!("[lyricora-desktop] Failed to initialize LyricoraCore: {err}");
                None
            }
        };

        let mut sleep_preventer = SleepPreventer::new_platform();
        if settings.prevent_sleep {
            if let Err(err) = sleep_preventer.set_enabled(true) {
                eprintln!("[lyricora-desktop] Failed to enable sleep prevention: {err}");
            }
        }

        let state = DesktopAppState::new(
            settings.view_mode,
            settings.always_on_top,
            settings.use_native_blur,
            sleep_preventer.is_enabled(),
            demo_mode,
        );

        (
            Self {
                core,
                playback_state: CorePlaybackState::new(),
                clock: SystemMonotonicClock::new(),
                sleep_preventer,
                settings,
                state,
            },
            Task::none(),
        )
    }

    fn subscription(&self) -> Subscription<Message> {
        let playback = playback_subscription(self.state.demo_mode).map(Message::Playback);

        if self.state.is_playing() {
            // 30 Hz in Ambient karaoke mode, 20 Hz in Mini/Full; zero timers when paused/stopped.
            let interval_ms = if self.state.view_mode == ViewMode::AmbientCanvas {
                33
            } else {
                50
            };
            let tick = iced::time::every(Duration::from_millis(interval_ms)).map(|_| Message::Tick);
            Subscription::batch([playback, tick])
        } else {
            playback
        }
    }

    fn maybe_scroll_task(&mut self, force: bool) -> Task<Message> {
        if self.state.view_mode != ViewMode::FullOverlay {
            return Task::none();
        }
        if let Some(y) = self.state.next_auto_scroll_offset(force) {
            operation::snap_to(lyrics_scroll_id(), RelativeOffset { x: 0.0, y })
        } else {
            Task::none()
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Playback(event) => {
                let now_ns = self.clock.now_ns();
                let maybe_new_track =
                    self.state
                        .apply_playback_event(&event, &self.playback_state, now_ns);

                if let Some(track) = maybe_new_track {
                    if self.state.demo_mode {
                        let (_, payload) = demo_track_and_lyrics();
                        self.state.apply_lyrics_result(&track.id, Ok(payload));
                        return self.maybe_scroll_task(true);
                    }

                    if let Some(core) = self.core.clone() {
                        core.cancel_active_fetch();
                        let track_id = track.id.clone();
                        let now_unix_secs = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs())
                            .unwrap_or(0);

                        return Task::perform(
                            async move {
                                let res = core
                                    .fetch_lyrics_async(track, now_unix_secs)
                                    .await
                                    .map_err(|e| e.to_string());
                                (track_id, res)
                            },
                            |(track_id, result)| Message::LyricsFetched { track_id, result },
                        );
                    }
                }
                self.maybe_scroll_task(false)
            }
            Message::LyricsFetched { track_id, result } => {
                self.state.apply_lyrics_result(&track_id, result);
                self.maybe_scroll_task(true)
            }
            Message::Tick => {
                self.state.tick(self.clock.now_ns());
                self.maybe_scroll_task(false)
            }
            Message::StartDrag => window::oldest()
                .then(|maybe_id| maybe_id.map(window::drag).unwrap_or_else(Task::none)),
            Message::SetViewMode(mode) => {
                self.state.view_mode = mode;
                self.settings.view_mode = mode;
                if let Err(err) = self.settings.save() {
                    eprintln!("[lyricora-desktop] Failed to persist settings: {err}");
                }
                let (w, h) = mode.window_size();
                let resizable = mode.is_resizable();
                let resize_task = window::oldest().then(move |maybe_id| {
                    if let Some(id) = maybe_id {
                        Task::batch([
                            window::set_resizable(id, resizable),
                            window::resize(id, Size::new(w, h)),
                        ])
                    } else {
                        Task::none()
                    }
                });
                let scroll_task = self.maybe_scroll_task(true);
                Task::batch([resize_task, scroll_task])
            }
            Message::SeekDemo(target_secs) => {
                let now_ns = self.clock.now_ns();
                self.state
                    .seek_demo_to(target_secs, &self.playback_state, now_ns);
                self.maybe_scroll_task(true)
            }
            Message::TogglePreventSleep => {
                let target = !self.state.prevent_sleep;
                match self.sleep_preventer.set_enabled(target) {
                    Ok(()) => {
                        self.state.prevent_sleep = self.sleep_preventer.is_enabled();
                        self.settings.prevent_sleep = self.state.prevent_sleep;
                        if let Err(err) = self.settings.save() {
                            eprintln!("[lyricora-desktop] Failed to persist settings: {err}");
                        }
                    }
                    Err(err) => {
                        eprintln!("[lyricora-desktop] Sleep prevention toggle failed: {err}");
                    }
                }
                Task::none()
            }
            Message::ToggleAlwaysOnTop => {
                self.state.always_on_top = !self.state.always_on_top;
                self.settings.always_on_top = self.state.always_on_top;
                if let Err(err) = self.settings.save() {
                    eprintln!("[lyricora-desktop] Failed to persist settings: {err}");
                }
                let level = if self.state.always_on_top {
                    Level::AlwaysOnTop
                } else {
                    Level::Normal
                };
                window::oldest().then(move |maybe_id| {
                    maybe_id
                        .map(|id| window::set_level(id, level))
                        .unwrap_or_else(Task::none)
                })
            }
            Message::TriggerClickThrough => {
                if self.state.click_through {
                    return Task::none();
                }
                self.state.click_through = true;
                let enable = window::oldest().then(|maybe_id| {
                    maybe_id
                        .map(window::enable_mouse_passthrough)
                        .unwrap_or_else(Task::none)
                });
                let restore = Task::perform(
                    async {
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    },
                    |_| Message::RestoreClickThrough,
                );
                Task::batch([enable, restore])
            }
            Message::RestoreClickThrough => {
                self.state.click_through = false;
                window::oldest().then(|maybe_id| {
                    maybe_id
                        .map(window::disable_mouse_passthrough)
                        .unwrap_or_else(Task::none)
                })
            }
            Message::Quit => iced::exit(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        match self.state.view_mode {
            ViewMode::MiniHud => ui::mini_hud::view(&self.state),
            ViewMode::FullOverlay => ui::full_overlay::view(&self.state),
            ViewMode::AmbientCanvas => ui::ambient_canvas::view(&self.state),
        }
    }
}
