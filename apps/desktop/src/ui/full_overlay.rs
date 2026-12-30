use iced::widget::{column, container, mouse_area, row, scrollable, text, Id};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

use crate::state::{DesktopAppState, LyricLinePhase, LyricsLoadState};
use crate::ui::common::{build_progress_bar, card_style, format_mm_ss, top_drag_bar};
use crate::Message;

pub fn lyrics_scroll_id() -> Id {
    Id::new("full-overlay-lyrics-scroll")
}

pub fn view(state: &DesktopAppState) -> Element<'_, Message> {
    let top_bar = top_drag_bar(state);

    let body: Element<'_, Message> = match &state.lyrics {
        LyricsLoadState::Idle => centered_message(
            "Waiting for Spotify…",
            if state.demo_mode {
                "Starting demo playback…"
            } else {
                "Play a track in Spotify (or run with --demo)"
            },
        ),
        LyricsLoadState::Loading => centered_message("Loading lyrics…", "Querying LRCLIB"),
        LyricsLoadState::Error(msg) => centered_message("Lyrics unavailable", msg),
        LyricsLoadState::Loaded(payload) if payload.is_instrumental => {
            centered_message("♪ Instrumental ♪", "No vocals detected for this track")
        }
        LyricsLoadState::Loaded(payload) if payload.lines.is_empty() => {
            centered_message("No lyrics found", "Try another track or check connection")
        }
        LyricsLoadState::Loaded(payload) => {
            let is_synced = payload.is_synced;
            let lines = state.full_overlay_lines();

            let mut list = column![].spacing(10).width(Length::Fill);

            // Top spacer so early active lines can sit closer to vertical center
            list = list.push(container(text("")).height(48));

            for line in lines {
                let (font_size, text_color, bg_color) = match line.phase {
                    LyricLinePhase::Active => (
                        20,
                        Color::WHITE,
                        Some(Color::from_rgba(1.0, 1.0, 1.0, 0.10)),
                    ),
                    LyricLinePhase::Past => (15, Color::from_rgba(1.0, 1.0, 1.0, 0.34), None),
                    LyricLinePhase::Future => (15, Color::from_rgba(1.0, 1.0, 1.0, 0.66), None),
                };

                let line_box = container(text(line.text).size(font_size).color(text_color))
                    .width(Length::Fill)
                    .padding([8, 12])
                    .style(move |_theme: &Theme| container::Style {
                        background: bg_color.map(Background::Color),
                        border: Border {
                            radius: 10.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    });

                let row_widget: Element<'_, Message> = if is_synced && state.demo_mode {
                    let target_secs = line.start_time;
                    mouse_area(line_box)
                        .on_press(Message::SeekDemo(target_secs))
                        .into()
                } else {
                    line_box.into()
                };

                list = list.push(row_widget);
            }

            if !is_synced {
                list = list.push(
                    container(
                        text("Unsynced lyrics — static display")
                            .size(11)
                            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.45)),
                    )
                    .padding([12, 12]),
                );
            }

            // Bottom spacer so late active lines also scroll comfortably into view
            list = list.push(container(text("")).height(96));

            scrollable(list)
                .id(lyrics_scroll_id())
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        }
    };

    let elapsed = format_mm_ss(state.current_position_secs);
    let total = format_mm_ss(state.snapshot.track_duration_secs);
    let footer_hint = if state.click_through {
        "Click-through active (restoring in 5s…)"
    } else if state.demo_mode {
        "Click any synced line to seek"
    } else {
        "Synced via lyricora-core"
    };

    let footer = column![
        build_progress_bar(state.progress_fraction()),
        row![
            text(elapsed)
                .size(11)
                .color(Color::from_rgba(1.0, 1.0, 1.0, 0.6)),
            container(
                text(footer_hint)
                    .size(10)
                    .color(if state.click_through {
                        Color::from_rgb8(0xff, 0xd1, 0x66)
                    } else {
                        Color::from_rgba(1.0, 1.0, 1.0, 0.42)
                    })
            )
            .width(Length::Fill)
            .align_x(Alignment::Center),
            text(total)
                .size(11)
                .color(Color::from_rgba(1.0, 1.0, 1.0, 0.6)),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    ]
    .spacing(6)
    .width(Length::Fill);

    let layout = column![top_bar, body, footer]
        .spacing(10)
        .width(Length::Fill)
        .height(Length::Fill);

    container(layout)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([12, 16])
        .style(card_style(state.use_native_blur, 20.0))
        .into()
}

fn centered_message<'a>(title: &'a str, subtitle: &'a str) -> Element<'a, Message> {
    container(
        column![
            text(title).size(18).color(Color::WHITE),
            text(subtitle)
                .size(12)
                .color(Color::from_rgba(0.78, 0.83, 0.91, 0.72)),
        ]
        .spacing(8)
        .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .into()
}
