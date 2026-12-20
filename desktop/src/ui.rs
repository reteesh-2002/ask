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
        let busy = self.job.is_some() || self.file_job.is_some() || self.preparing.is_some();
        let input = text_input(
            if self.reading || self.selection.is_some() {
                "What should ASK do with this text?"
            } else {
                "Type a question or local command"
            },
            &self.draft,
        )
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
        if let Some(p) = &self.pending {
            return crate::confirmation::view(p.path(), self.action_id);
        }
        let p = self.ink;
        let models = pick_list(self.models.as_slice(), Some(&self.model), Msg::Select)
            .width(218)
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
        if self.reading || self.selection.is_some() {
            if self.turns.is_empty() {
                head = head.push(
                    pick_list(
                        ["Instant", "Balanced", "Deep"],
                        Some(self.speed),
                        Msg::Speed,
                    )
                    .text_size(14),
                );
            } else {
                head = head.push(text("Esc to dismiss").size(13).color(p.muted));
            }
        }
        if self.job.is_none() && !self.turns.is_empty() && self.selection.is_some() {
            head = head.push(
                button("Back to text")
                    .on_press(Msg::Back)
                    .style(button::text),
            );
        }
        if self.original.is_some() && self.job.is_none() {
            head = head.push(
                button("Undo draft")
                    .on_press(Msg::UndoDraft)
                    .style(button::text),
            );
        }
        if !self.turns.is_empty() || self.selection.is_some() {
            head = head.push(
                button(text("Clear").size(14))
                    .on_press(Msg::Clear)
                    .style(button::text),
            );
        }
        head = head.push(
            button(text("Settings").size(14))
                .style(button::text)
                .on_press(Msg::Settings),
        );
        let mut page = column![
            space().height(14),
            centered(head.into()),
            space().height(14),
            line(p)
        ];
        if self.settings_open {
            let label = if super::tray::enabled() {
                "System tray · On"
            } else {
                "System tray · Off"
            };
            let hint = if self.tray_error {
                "Could not save tray setting."
            } else {
                "Super + A  ·  Ask about selected text"
            };
            page = page
                .push(centered(
                    row![
                        button(label).on_press(Msg::ToggleTray).style(button::text),
                        space::horizontal(),
                        text(hint).size(13).color(p.muted)
                    ]
                    .padding([8, 0])
                    .align_y(Center)
                    .into(),
                ))
                .push(line(p));
        }
        if self.reading {
            page = page.push(container(text("Reading selection…").color(p.muted)).center(Fill));
        } else if let Some(result) = &self.selection
            && self.turns.is_empty()
        {
            let file_mode = std::env::args().nth(1).as_deref() == Some("--files");
            let mut body = column![
                text(if file_mode {
                    "LOCAL FILES"
                } else if self.original.is_some() {
                    "SESSION DRAFT"
                } else if std::env::args().nth(1).as_deref() == Some("--stdin") {
                    "EDITOR INPUT"
                } else {
                    "PRIMARY SELECTION"
                })
                .font(Font::MONOSPACE)
                .size(13)
                .color(p.accent)
            ]
            .spacing(14);
            match result {
                Ok(value) => {
                    let actions = if file_mode {
                        row![
                            button("Summarize files").on_press(Msg::Quick("Summarize files")),
                            button("Find passages").on_press(Msg::FindFiles(false)),
                            button("Related terms").on_press(Msg::FindFiles(true))
                        ]
                    } else if value.trim_start().starts_with(['{', '[']) {
                        row![
                            button("Format JSON").on_press(Msg::Quick("Format JSON")),
                            button("Minify JSON").on_press(Msg::Quick("Minify JSON")),
                            button("Explain").on_press(Msg::Quick("Explain this text."))
                        ]
                    } else {
                        row![]
                    }
                    .spacing(6);
                    let preview = &value[..value.floor_char_boundary(value.len().min(6000))];
                    let label = if file_mode {
                        "Only these files · local excerpts with line numbers · no model"
                    } else if value.trim_start().starts_with(['{', '[']) {
                        "Local JSON · check the result before copying. Duplicate keys may be lost."
                    } else {
                        match self.speed {
                            "Instant" => {
                                "Local tools · No Ollama. Ask a question ending in ? to find matching passages."
                            }
                            "Deep" => {
                                "Full selection · Large documents may take hours. Cancel anytime."
                            }
                            _ => "Ask about the selection or describe what you want done.",
                        }
                    };
                    body = body
                        .push(
                            text(format!(
                                "{} words · {} bytes{}",
                                self.words,
                                value.len(),
                                if preview.len() < value.len() {
                                    " · Preview truncated"
                                } else {
                                    ""
                                }
                            ))
                            .color(p.accent)
                            .size(14),
                        )
                        .push(scrollable(text(preview).size(17)).height(Fill))
                        .push(text(label).size(13).color(p.muted));
                    if file_mode || value.trim_start().starts_with(['{', '[']) {
                        body = body.push(actions);
                    }
                    if self.original.is_some() {
                        body = body.push(button("Copy draft").on_press(Msg::CopyDraft));
                    }
                }
                Err(e) => {
                    body = body
                        .push(text(e))
                        .push(button("Use normal mode").on_press(Msg::Clear))
                }
            }
            page = page.push(
                container(centered(body.into()))
                    .padding([18, 0])
                    .height(Fill),
            );
        } else if self.turns.is_empty() {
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
                if running && self.selection.is_some() {
                    let progress = self.job.as_ref().map_or(0., |j| j.progress());
                    body = body
                        .push(
                            text(format!(
                                "{}% · {} words · {}s elapsed",
                                (progress * 100.) as usize,
                                self.words,
                                self.started.elapsed().as_secs()
                            ))
                            .color(p.muted),
                        )
                        .push(iced::widget::progress_bar(0.0..=1.0, progress).girth(6))
                        .push(button("Cancel").on_press(Msg::Stop).style(button::text));
                } else if t.answer.is_empty() && running {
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
                let status = if running && self.selection.is_some() {
                    ""
                } else {
                    &t.status
                };
                let mut meta =
                    row![text(status).size(12).color(p.muted), space::horizontal()].align_y(Center);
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
                if i + 1 == self.turns.len()
                    && let Some((old, new)) = self.revision()
                {
                    meta = meta.push(
                        button(if self.reviewing {
                            "Hide changes"
                        } else {
                            "Review"
                        })
                        .on_press(Msg::Review)
                        .style(button::text),
                    );
                    if self.reviewing {
                        body=body.push(text("Before").color(p.muted)).push(text(old)).push(text("After").color(p.muted)).push(text(new))
                        .push(text("Only the ASK draft changes. Copy to transfer it to your editor.").size(13))
                        .push(button("Use as draft").on_press(Msg::UseDraft));
                    }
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
                    text("Local session    /    Clear to forget")
                        .size(12)
                        .color(p.muted),
                )
                .padding(14)
                .center_x(Fill),
            )
            .into()
    }
}
