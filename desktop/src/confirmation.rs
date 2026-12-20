use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Color, Font, Length, Theme};

pub fn view(path: &str, id: u64) -> iced::Element<'_, crate::Msg> {
    let destination = container(
        scrollable(
            text(path)
                .size(13.0)
                .font(Font::MONOSPACE)
                .wrapping(text::Wrapping::WordOrGlyph)
                .width(Length::Fill),
        )
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .max_height(160.0)
    .padding(10.0)
    .style(container::rounded_box);

    let actions = container(
        row![
            button(text("Cancel"))
                .on_press(crate::Msg::Decide(id, false))
                .style(button::secondary),
            button(text("Create"))
                .on_press(crate::Msg::Decide(id, true))
                .style(button::primary),
        ]
        .spacing(8.0),
    )
    .width(Length::Fill)
    .align_x(Horizontal::Right);

    let card = container(
        column![
            text("Create this folder?").size(16.0),
            text("In Downloads · approval expires in 30 seconds").size(13.0),
            destination,
            actions,
        ]
        .spacing(10.0)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .max_width(460.0)
    .padding(16.0)
    .style(container::bordered_box);

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(16.0)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(backdrop_style)
        .into()
}

fn backdrop_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.55).into()),
        ..container::Style::default()
    }
}
