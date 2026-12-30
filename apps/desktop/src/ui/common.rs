use iced::gradient;
use iced::widget::{button, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Radians, Theme};
use lyricora_core::models::PlaybackStatus;

use crate::settings::ViewMode;
use crate::state::DesktopAppState;
use crate::Message;

/// Shared top drag strip with status dot, track title, mode switch, pin, 5s click-through, and close.
pub fn top_drag_bar(state: &DesktopAppState) -> Element<'_, Message> {
    let status_dot_color = match state.snapshot.status {
        PlaybackStatus::Playing => Color::from_rgb8(0x1d, 0xb9, 0x54),
        PlaybackStatus::Paused => Color::from_rgb8(0xff, 0xd1, 0x66),
        PlaybackStatus::Stopped | PlaybackStatus::Unknown => {
            Color::from_rgba(1.0, 1.0, 1.0, 0.35)
        }
    };

    let status_dot = container(text(""))
        .width(8)
        .height(8)
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(status_dot_color)),
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    let header_title = text(state.track_header())
        .size(11)
        .color(Color::from_rgba(1.0, 1.0, 1.0, 0.78));

    let mode_controls: Element<'_, Message> = {
        let mut buttons = row![].spacing(4).align_y(Alignment::Center);
        for mode in [ViewMode::MiniHud, ViewMode::FullOverlay, ViewMode::AmbientCanvas] {
            let active = state.view_mode == mode;
            let btn = button(text(mode.short_label()).size(10))
                .padding([2, 7])
                .style(pill_button(
                    if active {
                        Color::from_rgba8(0x4e, 0xa8, 0xde, 0.72)
                    } else {
                        Color::from_rgba(1.0, 1.0, 1.0, 0.12)
                    },
                    Color::WHITE,
                ))
                .on_press(Message::SetViewMode(mode));
            buttons = buttons.push(btn);
        }
        buttons.into()
    };

    let awake_btn = button(text("Awake").size(10))
        .padding([2, 7])
        .style(pill_button(
            if state.prevent_sleep {
                Color::from_rgba8(0x1d, 0xb9, 0x54, 0.72)
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.14)
            },
            Color::WHITE,
        ))
        .on_press(Message::TogglePreventSleep);

    let pin_btn = button(text(if state.always_on_top { "Pin" } else { "Unpin" }).size(10))
        .padding([2, 8])
        .style(pill_button(
            if state.always_on_top {
                Color::from_rgba8(0x1d, 0xb9, 0x54, 0.65)
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.14)
            },
            Color::WHITE,
        ))
        .on_press(Message::ToggleAlwaysOnTop);

    let passthrough_btn = button(text("5s").size(10))
        .padding([2, 7])
        .style(pill_button(
            if state.click_through {
                Color::from_rgba8(0xff, 0xd1, 0x66, 0.85)
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.14)
            },
            if state.click_through {
                Color::BLACK
            } else {
                Color::WHITE
            },
        ))
        .on_press(Message::TriggerClickThrough);

    let close_btn = button(text("×").size(12))
        .padding([1, 7])
        .style(pill_button(
            Color::from_rgba(1.0, 1.0, 1.0, 0.14),
            Color::WHITE,
        ))
        .on_press(Message::Quit);

    mouse_area(
        row![
            status_dot,
            header_title,
            container(text("")).width(Length::Fill),
            mode_controls,
            awake_btn,
            pin_btn,
            passthrough_btn,
            close_btn,
        ]
        .spacing(5)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .on_press(Message::StartDrag)
    .into()
}

pub fn build_progress_bar<'a>(fraction: f32) -> Element<'a, Message> {
    let clamped = fraction.clamp(0.0, 1.0);
    let filled_units = (clamped * 1000.0).round() as u16;
    let remaining_units = 1000u16.saturating_sub(filled_units);

    let track_bar: Element<'a, Message> = if filled_units == 0 {
        container(text("")).width(Length::Fill).height(3).into()
    } else if remaining_units == 0 {
        container(text(""))
            .width(Length::Fill)
            .height(3)
            .style(progress_fill_style)
            .into()
    } else {
        row![
            container(text(""))
                .width(Length::FillPortion(filled_units))
                .height(3)
                .style(progress_fill_style),
            container(text(""))
                .width(Length::FillPortion(remaining_units))
                .height(3),
        ]
        .width(Length::Fill)
        .into()
    };

    container(track_bar)
        .width(Length::Fill)
        .height(3)
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.14))),
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

pub fn card_style(native_blur: bool, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| {
        let background = if native_blur {
            Background::Color(Color::from_rgba8(0x10, 0x13, 0x1b, 0.68))
        } else {
            let grad = gradient::Linear::new(Radians(2.356))
                .add_stop(0.0, Color::from_rgba8(0x23, 0x18, 0x3e, 0.90))
                .add_stop(0.55, Color::from_rgba8(0x12, 0x1e, 0x31, 0.92))
                .add_stop(1.0, Color::from_rgba8(0x0c, 0x10, 0x19, 0.95));
            Background::Gradient(grad.into())
        };
        container::Style {
            background: Some(background),
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.18),
                width: 1.0,
                radius: radius.into(),
            },
            ..Default::default()
        }
    }
}

pub fn pill_button(bg: Color, fg: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let alpha = match status {
            button::Status::Hovered => (bg.a + 0.14).min(1.0),
            button::Status::Pressed => (bg.a - 0.1).max(0.1),
            _ => bg.a,
        };
        button::Style {
            background: Some(Background::Color(Color { a: alpha, ..bg })),
            text_color: fg,
            border: Border {
                radius: 10.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn format_mm_ss(secs: f64) -> String {
    let total = if secs.is_finite() && secs > 0.0 {
        secs.floor() as u64
    } else {
        0
    };
    format!("{:02}:{:02}", total / 60, total % 60)
}

fn progress_fill_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(0x1d, 0xb9, 0x54, 0.9))),
        border: Border {
            radius: 2.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}
