use std::time::Duration;

use iced::gradient;
use iced::widget::{button, column, container, mouse_area, row, text};
use iced::window::{self, Level};
use iced::{Alignment, Background, Border, Color, Element, Length, Radians, Size, Task, Theme};

fn main() -> iced::Result {
    let request_native_blur = std::env::args().any(|arg| arg == "--blur");

    iced::application(
        move || OverlaySpike::new(request_native_blur),
        OverlaySpike::update,
        OverlaySpike::view,
    )
    .title("Lyricora Spike (iced)")
    .window(window::Settings {
        size: Size::new(480.0, 156.0),
        decorations: false,
        transparent: true,
        blur: request_native_blur,
        level: Level::AlwaysOnTop,
        resizable: false,
        ..window::Settings::default()
    })
    .style(|_state, _theme| iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: Color::WHITE,
    })
    .run()
}

struct OverlaySpike {
    topmost: bool,
    native_blur: bool,
    click_through: bool,
    status_text: String,
}

#[derive(Debug, Clone)]
enum Message {
    StartDrag,
    ToggleTopmost,
    ToggleBlurStyle,
    TriggerClickThrough,
    RestoreClickThrough,
    Quit,
}

impl OverlaySpike {
    fn new(native_blur: bool) -> (Self, Task<Message>) {
        let status_text = if native_blur {
            "Started with --blur (compositor-dependent) • Drag top bar".to_string()
        } else {
            "Drag top bar • Pass --blur to test native blur • Test 5s click-through".to_string()
        };
        (
            Self {
                topmost: true,
                native_blur,
                click_through: false,
                status_text,
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartDrag => window::oldest().then(|maybe_id| {
                maybe_id.map(window::drag).unwrap_or_else(Task::none)
            }),
            Message::ToggleTopmost => {
                self.topmost = !self.topmost;
                let level = if self.topmost {
                    Level::AlwaysOnTop
                } else {
                    Level::Normal
                };
                self.status_text = if self.topmost {
                    "Always-on-top enabled via iced window::set_level".into()
                } else {
                    "Always-on-top disabled (Normal level)".into()
                };
                window::oldest().then(move |maybe_id| {
                    maybe_id
                        .map(|id| window::set_level(id, level))
                        .unwrap_or_else(Task::none)
                })
            }
            Message::ToggleBlurStyle => {
                self.native_blur = !self.native_blur;
                self.status_text = if self.native_blur {
                    "Translucent surface (launch with --blur to enable OS blur flag)".into()
                } else {
                    "Using pre-blurred ambient gradient fallback".into()
                };
                Task::none()
            }
            Message::TriggerClickThrough => {
                if self.click_through {
                    return Task::none();
                }
                self.click_through = true;
                self.status_text = "CLICK-THROUGH ACTIVE (restoring in 5s…)".into();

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
                self.click_through = false;
                self.status_text = "Click-through restored after 5s".into();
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
        let drag_bar = mouse_area(
            row![
                text("⋮⋮ Lyricora Spike — iced 0.14")
                    .size(12)
                    .color(Color::from_rgba(1.0, 1.0, 1.0, 0.72)),
                container(text("")).width(Length::Fill),
                button(text("×").size(14))
                    .padding([2, 8])
                    .style(pill_button(Color::from_rgba(1.0, 1.0, 1.0, 0.12), Color::WHITE))
                    .on_press(Message::Quit),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .on_press(Message::StartDrag);

        let lyric_line = text("♪ Dancing through the midnight neon lights ♪")
            .size(18)
            .color(Color::WHITE);

        let status_color = if self.click_through {
            Color::from_rgb8(0xff, 0xd1, 0x66)
        } else {
            Color::from_rgb8(0xc8, 0xd3, 0xe6)
        };
        let status = text(&self.status_text).size(11).color(status_color);

        let top_btn = button(text(if self.topmost { "Top: ON" } else { "Top: OFF" }).size(12))
            .padding([6, 14])
            .style(pill_button(
                if self.topmost {
                    Color::from_rgba8(0x1d, 0xb9, 0x54, 0.8)
                } else {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.14)
                },
                Color::WHITE,
            ))
            .on_press(Message::ToggleTopmost);

        let blur_btn = button(
            text(if self.native_blur {
                "Surface: Translucent"
            } else {
                "Surface: Fallback"
            })
            .size(12),
        )
        .padding([6, 14])
        .style(pill_button(
            if self.native_blur {
                Color::from_rgba8(0x4e, 0xa8, 0xde, 0.8)
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.14)
            },
            Color::WHITE,
        ))
        .on_press(Message::ToggleBlurStyle);

        let passthrough_btn = button(text("Click-through 5s").size(12))
            .padding([6, 14])
            .style(pill_button(
                if self.click_through {
                    Color::from_rgba8(0xff, 0xd1, 0x66, 0.85)
                } else {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.14)
                },
                if self.click_through {
                    Color::BLACK
                } else {
                    Color::WHITE
                },
            ))
            .on_press(Message::TriggerClickThrough);

        let controls = row![top_btn, blur_btn, passthrough_btn]
            .spacing(8)
            .align_y(Alignment::Center);

        let body = column![drag_bar, lyric_line, status, controls]
            .spacing(8)
            .align_x(Alignment::Center)
            .width(Length::Fill);

        let native_blur = self.native_blur;
        container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(14)
            .style(move |_theme: &Theme| {
                let background = if native_blur {
                    Background::Color(Color::from_rgba8(0x12, 0x15, 0x1e, 0.63))
                } else {
                    let grad = gradient::Linear::new(Radians(2.356))
                        .add_stop(0.0, Color::from_rgba8(0x2d, 0x1b, 0x4e, 0.88))
                        .add_stop(0.55, Color::from_rgba8(0x13, 0x25, 0x3c, 0.90))
                        .add_stop(1.0, Color::from_rgba8(0x0e, 0x13, 0x1f, 0.94));
                    Background::Gradient(grad.into())
                };
                container::Style {
                    background: Some(background),
                    border: Border {
                        color: Color::from_rgba(1.0, 1.0, 1.0, 0.19),
                        width: 1.0,
                        radius: 20.0.into(),
                    },
                    ..Default::default()
                }
            })
            .into()
    }
}

fn pill_button(
    bg: Color,
    fg: Color,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let alpha = match status {
            button::Status::Hovered => (bg.a + 0.12).min(1.0),
            button::Status::Pressed => (bg.a - 0.1).max(0.1),
            _ => bg.a,
        };
        button::Style {
            background: Some(Background::Color(Color { a: alpha, ..bg })),
            text_color: fg,
            border: Border {
                radius: 14.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}
