mod playback;
mod settings;
mod state;
mod ui;

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iced::window::{self, Level};
use iced::{Color, Element, Size, Subscription, Task};
use lyricora_core::models::{LyricsPayload, PlaybackEvent};
use lyricora_core::LyricoraCore;
use lyricora_platform_media::{CorePlaybackState, MonotonicClock, SystemMonotonicClock};

use crate::playback::playback_subscription;
use crate::settings::{cache_dir, DesktopSettings};
use crate::state::{demo_track_and_lyrics, DesktopAppState};
use crate::ui::mini_hud::{MINI_HUD_HEIGHT, MINI_HUD_WIDTH};

fn main() -> iced::Result {
    let args: Vec<String> = std::env::args().collect();
    let demo_mode = args.iter().any(|a| a == "--demo");
    let blur_flag = args.iter().any(|a| a == "--blur");

    let mut persisted = DesktopSettings::load();
    if blur_flag {
        persisted.use_native_blur = true;
    }

    let initial_level = if persisted.always_on_top {
        Level::AlwaysOnTop
    } else {
        Level::Normal
    };
    let initial_blur = persisted.use_native_blur;

    iced::application(
        move || LyricoraDesktop::new(persisted.clone(), demo_mode),
        LyricoraDesktop::update,
        LyricoraDesktop::view,
    )
    .title("Lyricora")
    .subscription(LyricoraDesktop::subscription)
    .window(window::Settings {
        size: Size::new(MINI_HUD_WIDTH, MINI_HUD_HEIGHT),
        decorations: false,
        transparent: true,
        blur: initial_blur,
        level: initial_level,
        resizable: false,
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

        let state = DesktopAppState::new(
            settings.always_on_top,
            settings.use_native_blur,
            demo_mode,
        );

        (
            Self {
                core,
                playback_state: CorePlaybackState::new(),
                clock: SystemMonotonicClock::new(),
                settings,
                state,
            },
            Task::none(),
        )
    }

    fn subscription(&self) -> Subscription<Message> {
        let playback = playback_subscription(self.state.demo_mode).map(Message::Playback);

        if self.state.is_playing() {
            // 20 Hz interpolation tick while playing; zero timers when paused/stopped.
            let tick = iced::time::every(Duration::from_millis(50)).map(|_| Message::Tick);
            Subscription::batch([playback, tick])
        } else {
            playback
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
                        return Task::none();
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
                Task::none()
            }
            Message::LyricsFetched { track_id, result } => {
                self.state.apply_lyrics_result(&track_id, result);
                Task::none()
            }
            Message::Tick => {
                self.state.tick(self.clock.now_ns());
                Task::none()
            }
            Message::StartDrag => window::oldest()
                .then(|maybe_id| maybe_id.map(window::drag).unwrap_or_else(Task::none)),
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
        ui::mini_hud::view(&self.state)
    }
}
