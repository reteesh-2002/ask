use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Color, Font, Length, Theme};

pub fn view(
    path: String,
    id: u64,
    label: &'static str,
    count: usize,
    enabled: bool,
) -> iced::Element<'static, crate::Msg> {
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
            button(text(label))
                .on_press_maybe(enabled.then_some(crate::Msg::Decide(id, true)))
                .style(button::primary),
        ]
        .spacing(8.0),
    )
    .width(Length::Fill)
    .align_x(Horizontal::Right);

    let mut body = column![
        text(format!("{label}?")).size(18),
        text("Approval expires in 30 seconds").size(13),
        destination
    ]
    .spacing(10)
    .width(Length::Fill);
    if count > 1 {
        let mut options = iced::widget::Column::new();
        for i in 0..count {
            options = options.push(
                button(text(format!("Exclude item {}", i + 1)))
                    .on_press(crate::Msg::Omit(id, i))
                    .style(button::text),
            );
        }
        body = body.push(scrollable(options).height(70));
    }
    let card = container(body.push(actions))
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
