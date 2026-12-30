use std::convert::Infallible;

use iced::font;
use iced::gradient;
use iced::widget::{column, container, rich_text, row, span, text};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Radians, Theme};

use crate::state::{DesktopAppState, KaraokeWordSpan};
use crate::ui::common::{build_progress_bar, format_mm_ss, top_drag_bar};
use crate::Message;

pub fn view(state: &DesktopAppState) -> Element<'_, Message> {
    let top_bar = top_drag_bar(state);
    let stage = state.ambient_stage();

    let mut stage_col = column![].spacing(18).align_x(Alignment::Center).width(Length::Fill);

    // Subtle track & album badge above the stage
    if let Some(track) = &state.snapshot.track {
        let subtitle = if track.album.is_empty() {
            track.artist.clone()
        } else {
            format!("{} • {}", track.artist, track.album)
        };
        stage_col = stage_col.push(
            column![
                text(&track.title).size(15).color(Color::from_rgba(1.0, 1.0, 1.0, 0.88)),
                text(subtitle).size(12).color(Color::from_rgba(1.0, 1.0, 1.0, 0.52)),
            ]
            .spacing(2)
            .align_x(Alignment::Center),
        );
    }

    // Past line
    let past_text = stage.past_line.unwrap_or_default();
    stage_col = stage_col.push(
        text(past_text)
            .size(18)
            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.32)),
    );

    // Active line with word-by-word karaoke fill when word timing exists
    let active_element: Element<'_, Message> = if !stage.karaoke_words.is_empty() {
        render_karaoke_line(&stage.karaoke_words)
    } else {
        text(stage.active_text)
            .size(34)
            .font(Font {
                weight: font::Weight::Bold,
                ..Font::default()
            })
            .color(Color::WHITE)
            .into()
    };
    stage_col = stage_col.push(
        container(active_element)
            .padding([12, 24])
            .center_x(Length::Fill),
    );

    // Up to 2 upcoming lines with progressive opacity fade
    for (idx, next_line) in stage.next_lines.into_iter().enumerate() {
        let (size, alpha) = if idx == 0 { (20, 0.62) } else { (16, 0.38) };
        stage_col = stage_col.push(
            text(next_line)
                .size(size)
                .color(Color::from_rgba(1.0, 1.0, 1.0, alpha)),
        );
    }

    let center_stage = container(stage_col)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);

    let elapsed = format_mm_ss(state.current_position_secs);
    let total = format_mm_ss(state.snapshot.track_duration_secs);
    let footer_hint = if state.click_through {
        "Click-through active (restoring in 5s…)"
    } else if state.use_native_blur {
        "Ambient Canvas • Native blur"
    } else {
        "Ambient Canvas • Harmonic backdrop"
    };

    let footer = column![
        build_progress_bar(state.progress_fraction()),
        row![
            text(elapsed)
                .size(11)
                .color(Color::from_rgba(1.0, 1.0, 1.0, 0.62)),
            container(
                text(footer_hint)
                    .size(11)
                    .color(if state.click_through {
                        Color::from_rgb8(0xff, 0xd1, 0x66)
                    } else {
                        Color::from_rgba(1.0, 1.0, 1.0, 0.45)
                    })
            )
            .width(Length::Fill)
            .align_x(Alignment::Center),
            text(total)
                .size(11)
                .color(Color::from_rgba(1.0, 1.0, 1.0, 0.62)),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    ]
    .spacing(6)
    .width(Length::Fill);

    let layout = column![top_bar, center_stage, footer]
        .spacing(12)
        .width(Length::Fill)
        .height(Length::Fill);

    let native_blur = state.use_native_blur;
    let palette = state.ambient_palette_rgb();
    // Gentle slow breathing angle shift while playing
    let breathing_angle = 2.15 + (state.current_position_secs * 0.08).sin() as f32 * 0.35;

    container(layout)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([16, 22])
        .style(move |_theme: &Theme| {
            let background = if native_blur {
                Background::Color(Color::from_rgba8(
                    palette[0].0,
                    palette[0].1,
                    palette[0].2,
                    0.56,
                ))
            } else {
                let grad = gradient::Linear::new(Radians(breathing_angle))
                    .add_stop(
                        0.0,
                        Color::from_rgba8(palette[0].0, palette[0].1, palette[0].2, 0.94),
                    )
                    .add_stop(
                        0.52,
                        Color::from_rgba8(palette[1].0, palette[1].1, palette[1].2, 0.95),
                    )
                    .add_stop(
                        1.0,
                        Color::from_rgba8(palette[2].0, palette[2].1, palette[2].2, 0.97),
                    );
                Background::Gradient(grad.into())
            };
            container::Style {
                background: Some(background),
                border: Border {
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.16),
                    width: 1.0,
                    radius: 22.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}

fn render_karaoke_line<'a>(words: &[KaraokeWordSpan]) -> Element<'a, Message> {
    let bold = Font {
        weight: font::Weight::Bold,
        ..Font::default()
    };

    let mut spans = Vec::with_capacity(words.len() * 2);
    for (idx, word) in words.iter().enumerate() {
        if idx > 0 {
            spans.push(span::<Infallible, Font>(" "));
        }

        let p = word.progress.clamp(0.0, 1.0) as f32;
        let color = if p >= 1.0 {
            // Completed word: luminous pure white
            Color::WHITE
        } else if p > 0.0 {
            // Actively singing word: interpolate cyan-lavender lead glow -> crisp white
            Color::from_rgba(
                0.62 + 0.38 * p,
                0.90 + 0.10 * p,
                1.0,
                0.82 + 0.18 * p,
            )
        } else {
            // Upcoming word: soft dimmed white
            Color::from_rgba(1.0, 1.0, 1.0, 0.34)
        };

        spans.push(
            span::<Infallible, Font>(word.text.clone())
                .color(color)
                .font(bold),
        );
    }

    rich_text(spans)
        .on_link_click(iced::never)
        .size(34)
        .align_x(Alignment::Center)
        .into()
}
