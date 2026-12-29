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
const SEARCH: &str = "M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0M16 16l6 6";
const FOLDER: &str = "M2 5h8l2 3h10v12H2zM12 11v6m-3-3h6";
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
    .on_press(Msg::Suggest(q))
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
                "What do you need?"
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
        if let Some(p) = &self.manage.pending {
            return crate::confirmation::view(
                crate::clean(&p.action.describe()),
                self.action_id,
                p.action.label(),
                p.action.count(),
                p.action.ready(),
            );
        }
        if let Some(p) = &self.pending {
            return crate::confirmation::view(
                p.path().into(),
                self.action_id,
                "Create folder",
                1,
                true,
            );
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

        let mut head = row![
            icon(LAYERS, p.accent, 18.),
            text("ASK").size(16),
            space::horizontal()
        ]
        .spacing(8)
        .align_y(Center);
        if self.turns.is_empty() {
            let action = if self.selection.is_some() || self.reading {
                button(if self.reading {
                    "Cancel"
                } else {
                    "Remove selection"
                })
                .on_press(Msg::Detach)
            } else {
                button("Use selection").on_press(Msg::Attach)
            };
            head = head.push(action.style(button::text));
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
        if !self.turns.is_empty() {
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
                "Super + A  ·  Toggle ASK"
            };
            page = page.push(centered(
                row![
                    text("Model").size(14),
                    models,
                    space::horizontal(),
                    text("Text mode").size(14),
                    pick_list(
                        ["Instant", "Balanced", "Deep"],
                        Some(self.speed),
                        Msg::Speed
                    )
                    .text_size(14)
                ]
                .spacing(8)
                .padding([8, 0])
                .align_y(Center)
                .into(),
            ));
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
                        .push(button("Continue without text").on_press(Msg::Detach))
                }
            }
            page = page.push(
                container(centered(body.into()))
                    .padding([18, 0])
                    .height(Fill),
            );
        } else if self.turns.is_empty() {
            let home = column![
                text("What can I help you find?")
                    .size(if self.compact { 24 } else { 29 })
                    .color(p.fg),
                space().height(12),
                line(p),
                shortcut(
                    p,
                    self.compact,
                    "01",
                    SEARCH,
                    "Find my resumes",
                    "Find my resumes in Documents"
                ),
                line(p),
                shortcut(
                    p,
                    self.compact,
                    "02",
                    FOLDER,
                    "Create a folder",
                    "Create a folder in Downloads named "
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
                if i + 1 == self.turns.len() && self.file_job.is_some() {
                    body = body.push(button("Cancel").on_press(Msg::Stop).style(button::text));
                } else if running && self.selection.is_some() {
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
                        body = body.push(text(line).size(16).wrapping(text::Wrapping::WordOrGlyph))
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
        if let (Some(i), Some(search)) = (self.cursor, &self.search)
            && let Some(detail) = search.detail(i)
        {
            let info = column![
                text("↑ ↓   Browse results").size(13).color(p.accent),
                text(crate::clean(&detail))
                    .size(14)
                    .wrapping(text::Wrapping::WordOrGlyph)
            ]
            .spacing(4);
            page = page.push(centered(container(scrollable(info)).max_height(100).into()));
        }
        if let Some((id, path)) = self.search.as_ref().and_then(|s| s.subject()) {
            let chip = row![
                text(crate::clean(path))
                    .width(Fill)
                    .size(14)
                    .color(p.accent)
                    .wrapping(text::Wrapping::WordOrGlyph),
                button("Remove")
                    .style(button::text)
                    .on_press(Msg::ForgetFile(id))
            ]
            .align_y(Center)
            .spacing(8);
            page = page.push(centered(container(scrollable(chip)).max_height(72).into()));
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
