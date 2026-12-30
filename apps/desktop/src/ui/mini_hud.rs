use iced::widget::{column, container, text};
use iced::{Alignment, Color, Element, Length};

use crate::state::DesktopAppState;
use crate::ui::common::{build_progress_bar, card_style, top_drag_bar};
use crate::Message;

pub fn view(state: &DesktopAppState) -> Element<'_, Message> {
    let top_bar = top_drag_bar(state);

    let lines = state.mini_hud_lines();
    let primary_lyric = text(lines.primary).size(16).color(Color::WHITE);

    let secondary_color = if state.click_through {
        Color::from_rgb8(0xff, 0xd1, 0x66)
    } else {
        Color::from_rgba(0.78, 0.83, 0.91, 0.72)
    };
    let secondary_lyric = text(lines.secondary.unwrap_or_default())
        .size(11)
        .color(secondary_color);

    let progress_bar = build_progress_bar(state.progress_fraction());

    let content = column![top_bar, primary_lyric, secondary_lyric, progress_bar]
        .spacing(5)
        .align_x(Alignment::Center)
        .width(Length::Fill);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([10, 14])
        .style(card_style(state.use_native_blur, 18.0))
        .into()
}
