use super::{
    App, Msg,
    palette::{Ink, mix},
};
use iced::{
    Border, Center, Color, Element, Fill, Font, Right,
    widget::{
        Column, button, column, container, markdown, pick_list, row, scrollable, space, svg, text,
        text_input,
    },
};
type View<'a> = Element<'a, Msg>;
const PLUS: &str = "M12 5v14M5 12h14";
const ARROW: &str = "M12 20V4m-7 7 7-7 7 7";
const STOP: &str = "M6 6h12v12H6z";
const COPY: &str = "M9 9h11v12H9zM15 6V3H4v12h2";
const CPU: &str = "M5 5h14v14H5zM9 9h6v6H9zM9 2v3m6-3v3M9 19v3m6-3v3M2 9h3m-3 6h3m14-6h3m-3 6h3";
const PULSE: &str = "M2 12h5l3-8 4 16 3-8h5";
const LAYERS: &str = "M2 7l10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5";
fn icon(path: &str, c: Color, size: f32) -> View<'static> {
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="{path}" stroke="black" fill="none" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8"/></svg>"#
    );
    image(data, c, size)
}
fn image(data: String, c: Color, size: f32) -> View<'static> {
    svg(svg::Handle::from_memory(data.into_bytes()))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(c) })
        .into()
}
fn logo(c: Color, size: f32) -> View<'static> {
    let petals = (0..12)
        .map(|i| {
            format!(
                r#"<ellipse cx="50" cy="31" rx="11" ry="27" transform="rotate({} 50 50)"/>"#,
                i * 30
            )
        })
        .collect::<String>();
    image(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><g stroke="black" stroke-width="3" fill="none">{petals}</g></svg>"#
        ),
        c,
        size,
    )
}
fn border(c: Color, r: f32) -> Border {
    Border {
        color: c,
        width: 1.,
        radius: r.into(),
    }
}
fn pill(p: Ink, label: &'static str, path: &str, msg: Msg) -> View<'static> {
    button(
        row![icon(path, p.accent, 16.), text(label).size(14)]
            .align_y(Center)
            .spacing(8),
    )
    .on_press(msg)
    .padding([9, 11])
    .style(move |_, s| button::Style {
        background: Some(
            if s == button::Status::Hovered {
                p.card
            } else {
                p.bg
            }
            .into(),
        ),
        text_color: p.fg,
        border: border(
            if s == button::Status::Hovered {
                p.accent
            } else {
                p.line
            },
            24.,
        ),
        ..Default::default()
    })
    .into()
}
fn centered(content: View<'_>) -> View<'_> {
    container(container(content).max_width(760).width(Fill))
        .padding([0, 24])
        .center_x(Fill)
        .into()
}
impl App {
    fn composer(&self) -> View<'_> {
        let p = self.ink;
        let busy = self.job.is_some();
        let input = text_input("Ask anything…", &self.draft)
            .id("entry")
            .on_input(Msg::Edit)
            .on_submit(Msg::Send)
            .padding([6, 4])
            .size(18)
            .style(move |_, _| text_input::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
                placeholder: p.muted,
                value: p.fg,
                icon: p.fg,
                selection: mix(p.card, p.accent, 0.35),
            });
        let models = pick_list(self.models.as_slice(), Some(&self.model), Msg::Select)
            .text_size(14)
            .padding([6, 4])
            .style(move |_, _| pick_list::Style {
                text_color: p.fg,
                placeholder_color: p.muted,
                handle_color: p.muted,
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
            });
        let action = button(icon(if busy { STOP } else { ARROW }, p.on, 20.))
            .padding(10)
            .on_press(if busy { Msg::Stop } else { Msg::Send })
            .style(move |_, s| button::Style {
                background: Some(
                    if s == button::Status::Hovered {
                        mix(p.accent, p.bg, 0.12)
                    } else {
                        p.accent
                    }
                    .into(),
                ),
                border: Border::default().rounded(30),
                ..Default::default()
            });
        let bar = row![
            icon(LAYERS, p.muted, 17.),
            models,
            space::horizontal(),
            action
        ]
        .spacing(6)
        .align_y(Center);
        container(column![input, bar].spacing(15))
            .padding(16)
            .width(Fill)
            .style(move |_| container::Style {
                background: Some(p.card.into()),
                border: border(p.line, 23.),
                ..Default::default()
            })
            .into()
    }
    pub fn layout(&self) -> View<'_> {
        let p = self.ink;
        let head = row![
            logo(p.accent, 29.),
            text("Ask").size(22).font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            }),
            space::horizontal(),
            pill(p, "New chat", PLUS, Msg::Clear)
        ]
        .align_y(Center)
        .spacing(9);
        let mut page = column![container(head).padding([18, 24])];
        if self.turns.is_empty() {
            let actions = iced::widget::Row::new()
                .push(pill(p, "System overview", PULSE, Msg::Quick("stats")))
                .push(pill(p, "Memory usage", CPU, Msg::Quick("topmem")))
                .push(pill(p, "Local models", LAYERS, Msg::Quick("inventory")))
                .spacing(10)
                .wrap();
            let home = column![
                logo(p.accent, if self.compact { 40. } else { 72. }),
                text("What’s on your mind?").size(if self.compact { 28 } else { 37 }),
                space().height(8),
                self.composer(),
                actions
            ]
            .align_x(Center)
            .spacing(if self.compact { 10 } else { 20 });
            page = page
                .push(container(centered(home.into())).center_y(Fill))
                .push(space().height(if self.compact { 0 } else { 65 }));
        } else {
            let mut feed = Column::new().spacing(30).padding([20, 0]);
            for (i, t) in self.turns.iter().enumerate() {
                let bubble = container(text(&t.q).size(16))
                    .padding([12, 18])
                    .max_width(540)
                    .style(move |_| container::Style {
                        background: Some(mix(p.bg, p.accent, 0.12).into()),
                        border: Border::default().rounded(20),
                        ..Default::default()
                    });
                feed = feed.push(container(bubble).align_x(Right).width(Fill));
                let mut body = Column::new().spacing(10).width(Fill);
                let running = i + 1 == self.turns.len() && self.job.is_some();
                if t.answer.is_empty() && running {
                    body = body.push(
                        text(format!(
                            "Working{}",
                            ".".repeat(1 + (self.tick as usize / 6) % 3)
                        ))
                        .color(p.muted),
                    );
                } else if t.q == "stats" && t.answer.starts_with("RAM ") {
                    let mut rows = Column::new().spacing(14);
                    for line in t.answer.lines() {
                        let (name, value) = line.split_once(' ').unwrap_or(("", line));
                        let (name, value) = match name {
                            "Visible" => (
                                "Processes",
                                value.strip_prefix("processes ").unwrap_or(value),
                            ),
                            "Network" => (name, value.strip_prefix("counters ").unwrap_or(value)),
                            _ => (name, value),
                        };
                        rows = rows.push(row![
                            text(name).width(90).size(15).color(p.muted),
                            text(value).width(Fill).size(15)
                        ]);
                    }
                    body = body.push(text("System overview").size(19)).push(
                        container(rows)
                            .padding(18)
                            .style(move |_| container::Style {
                                background: Some(p.card.into()),
                                border: border(p.line, 16.),
                                ..Default::default()
                            }),
                    );
                } else if !t.doc.is_empty() {
                    body = body.push(markdown::view(&t.doc, p.theme()).map(|_| Msg::Ignore));
                } else {
                    for line in t.answer.lines() {
                        body = body.push(text(line).size(16))
                    }
                }
                let mut meta = row![text(&t.status).size(12).color(p.muted), space::horizontal()]
                    .align_y(Center);
                if !running && !t.answer.is_empty() {
                    meta = meta.push(
                        button(if self.copied == Some(i) {
                            text("Copied").size(12).into()
                        } else {
                            icon(COPY, p.muted, 16.)
                        })
                        .on_press(Msg::Copy(i))
                        .style(button::text),
                    );
                }
                body = body.push(meta);
                feed = feed.push(row![logo(p.accent, 24.), body].spacing(14));
            }
            page = page
                .push(scrollable(centered(feed.into())).height(Fill).id("feed"))
                .push(centered(self.composer()));
        }
        page.push(
            container(
                text("Local  ·  Each prompt is independent")
                    .size(12)
                    .color(p.muted),
            )
            .padding(14)
            .center_x(Fill),
        )
        .into()
    }
}
