use super::{
    App, Msg,
    palette::{Ink, mix},
};
use iced::{
    Border, Center, Color, Element, Fill, Font,
    widget::{
        Column, button, column, container, markdown, pick_list, row, scrollable, space, svg, text,
        text_input,
    },
};
type View<'a> = Element<'a, Msg>;

const ARROW: &str = "M3 12h17m-7-7 7 7-7 7";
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
fn masthead(p: Ink, compact: bool) -> View<'static> {
    let mark = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 174 60"><path fill="black" fill-rule="evenodd" d="M0 57L33 3H49L56 57H42L41 47H22L16 57ZM29 35H40L38 18ZM63 57L66 44H95L97 36H74L67 28L72 10L81 3H119L116 16H85L83 24H106L113 32L108 50L99 57ZM115 57L129 3H143L137 25L158 3H174L147 31L160 57H144L134 36L129 57Z"/></svg>"#;
    let word = svg(svg::Handle::from_memory(mark.as_bytes()))
        .width(if compact { 110 } else { 158 })
        .height(if compact { 40 } else { 56 })
        .style(move |_, _| svg::Style {
            color: Some(p.accent),
        });
    let mut lines = String::new();
    for i in 0..38 {
        let t = i as f32 / 37.;
        lines.push_str(&format!(
            r#"<path d="M0 82 C150 82 160 {} 260 {} S400 {} 508 {} S622 82 700 82" opacity="{}"/>"#,
            90. - t * 85.,
            89. - t * 40.,
            -60. + t * 212.,
            55. + t * 28.,
            0.22 + t * 0.62
        ));
    }
    let art = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 700 128"><g stroke="black" stroke-width="1.2" fill="none">{lines}</g></svg>"#
    );
    let waves = svg(svg::Handle::from_memory(art.into_bytes()))
        .width(Fill)
        .height(if compact { 50 } else { 126 })
        .style(move |_, _| svg::Style {
            color: Some(p.accent),
        });
    row![word, waves].spacing(30).align_y(Center).into()
}
fn line(p: Ink) -> View<'static> {
    container(space())
        .width(Fill)
        .height(1)
        .style(move |_| container::Style {
            background: Some(p.line.into()),
            ..Default::default()
        })
        .into()
}
fn shortcut(
    p: Ink,
    compact: bool,
    n: &'static str,
    path: &str,
    label: &'static str,
    q: &'static str,
) -> View<'static> {
    button(
        row![
            text(n).size(13).font(Font::MONOSPACE).color(p.muted),
            icon(path, p.accent, 19.),
            text(label).size(17),
            space::horizontal(),
            icon(ARROW, p.muted, 17.)
        ]
        .align_y(Center)
        .spacing(18),
    )
    .padding([if compact { 10 } else { 18 }, 8])
    .on_press(Msg::Quick(q))
    .style(move |_, s| button::Style {
        text_color: p.fg,
        background: Some(
            if s == button::Status::Hovered {
                p.card
            } else {
                p.bg
            }
            .into(),
        ),
        ..Default::default()
    })
    .into()
}
fn border(c: Color, r: f32) -> Border {
    Border {
        color: c,
        width: 1.,
        radius: r.into(),
    }
}
fn centered(content: View<'_>) -> View<'_> {
    container(container(content).max_width(840).width(Fill))
        .padding([0, 24])
        .center_x(Fill)
        .into()
}
impl App {
    fn composer(&self) -> View<'_> {
        let p = self.ink;
        let busy = self.job.is_some();
        let input = text_input("Type a question or local command", &self.draft)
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
                border: Border::default().rounded(6),
                ..Default::default()
            });
        container(
            row![text("❯").size(20).color(p.accent), input, action]
                .spacing(10)
                .align_y(Center),
        )
        .padding([9, 12])
        .width(Fill)
        .style(move |_| container::Style {
            background: Some(p.card.into()),
            border: border(p.line, 9.),
            ..Default::default()
        })
        .into()
    }
    pub fn layout(&self) -> View<'_> {
        let p = self.ink;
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

        let mut head = row![icon(LAYERS, p.accent, 18.), models, space::horizontal()]
            .spacing(10)
            .align_y(Center);
        if !self.turns.is_empty() {
            head = head.push(
                button(text("Clear").size(14))
                    .on_press(Msg::Clear)
                    .style(button::text),
            );
        }
        let mut page = column![
            space().height(14),
            centered(head.into()),
            space().height(14),
            line(p)
        ];
        if self.turns.is_empty() {
            let home = column![
                masthead(p, self.compact),
                space().height(if self.compact { 12 } else { 26 }),
                text("LOCAL TOOLS")
                    .font(Font::MONOSPACE)
                    .color(p.muted)
                    .size(13),
                space().height(12),
                line(p),
                shortcut(p, self.compact, "01", PULSE, "System overview", "stats"),
                line(p),
                shortcut(p, self.compact, "02", CPU, "Memory by process", "topmem"),
                line(p),
                shortcut(
                    p,
                    self.compact,
                    "03",
                    LAYERS,
                    "Model inventory",
                    "inventory"
                ),
                line(p)
            ];
            page = page.push(container(centered(home.into())).center_y(Fill));
        } else {
            let mut feed = Column::new().spacing(30).padding([20, 0]);
            for (i, t) in self.turns.iter().enumerate() {
                feed = feed.push(
                    row![
                        text(format!("{:02}", i + 1))
                            .font(Font::MONOSPACE)
                            .size(15)
                            .color(p.accent),
                        text(&t.q).size(19)
                    ]
                    .spacing(18)
                    .align_y(Center),
                );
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
                                border: border(p.line, 8.),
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
                feed = feed
                    .push(container(body).padding(iced::Padding::default().left(36)))
                    .push(line(p));
            }
            page = page.push(scrollable(centered(feed.into())).height(Fill).id("feed"));
        }
        page.push(space().height(12))
            .push(centered(self.composer()))
            .push(
                container(
                    text("Local session    /    Independent prompts")
                        .size(12)
                        .color(p.muted),
                )
                .padding(14)
                .center_x(Fill),
            )
            .into()
    }
}
