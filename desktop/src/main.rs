mod job;
mod palette;
mod ui;
use iced::{
    Element, Subscription, Task,
    widget::{markdown, operation},
};
use job::{Job, cli};
use palette::Ink;
use std::time::Duration;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Ask")
        .theme(|s: &App| s.ink.theme())
        .window(iced::window::Settings {
            size: iced::Size::new(1060., 760.),
            min_size: Some(iced::Size::new(520., 480.)),
            ..Default::default()
        })
        .subscription(App::subscription)
        .run()
}

struct App {
    compact: bool,
    ink: Ink,
    models: Vec<String>,
    model: String,
    draft: String,
    turns: Vec<Turn>,
    job: Option<Job>,
    inventory: Option<Job>,
    tick: u32,
    copied: Option<usize>,
}
struct Turn {
    q: String,
    answer: String,
    status: String,
    doc: Vec<markdown::Item>,
}
#[derive(Debug, Clone)]
enum Msg {
    Resize(bool),
    Theme,
    Tick,
    Edit(String),
    Select(String),
    Send,
    Quick(&'static str),
    Stop,
    Clear,
    Copy(usize),
    Ignore,
}

impl App {
    fn new() -> (Self, Task<Msg>) {
        (
            Self {
                compact: false,
                ink: Ink::load().unwrap_or_else(Ink::neutral),
                models: vec!["auto".into()],
                model: "auto".into(),
                draft: String::new(),
                turns: vec![],
                job: None,
                inventory: Job::start(cli().arg("models")).ok(),
                tick: 0,
                copied: None,
            },
            operation::focus("entry"),
        )
    }
    fn subscription(&self) -> Subscription<Msg> {
        let palette = iced::time::every(Duration::from_millis(700)).map(|_| Msg::Theme);
        let palette = Subscription::batch([
            palette,
            iced::window::resize_events().map(|(_, size)| Msg::Resize(size.height < 625.)),
        ]);
        if self.inventory.is_some() || self.job.is_some() {
            Subscription::batch([
                palette,
                iced::time::every(Duration::from_millis(60)).map(|_| Msg::Tick),
            ])
        } else {
            palette
        }
    }
    fn update(&mut self, message: Msg) -> Task<Msg> {
        match message {
            Msg::Resize(value) => self.compact = value,
            Msg::Ignore => {}
            Msg::Theme => {
                if let Some(ink) = Ink::load() {
                    self.ink = ink
                }
            }
            Msg::Tick => {
                self.tick = self.tick.wrapping_add(1);
                if let Some(j) = &mut self.inventory
                    && j.poll()
                {
                    self.models.extend(
                        j.output()
                            .lines()
                            .filter(|s| !s.is_empty() && *s != "auto")
                            .map(str::to_owned),
                    );
                    self.inventory = None;
                }
                if let Some(j) = &mut self.job {
                    let done = j.poll();
                    let turn = self.turns.last_mut().unwrap();
                    let answer = j.output();
                    let changed = answer != turn.answer;
                    turn.answer = answer;
                    turn.status = j.status();
                    if done {
                        if turn.answer.is_empty() {
                            turn.answer = if turn.status.is_empty() {
                                "No response received.".into()
                            } else {
                                std::mem::take(&mut turn.status)
                            };
                        }
                        if !matches!(turn.q.as_str(), "stats" | "inventory" | "topmem") {
                            turn.doc = markdown::parse(&turn.answer).collect();
                        }
                        self.job = None;
                    }
                    if changed || done {
                        return operation::snap_to_end("feed");
                    }
                }
            }
            Msg::Edit(s) => self.draft = s.chars().take(4000).collect(),
            Msg::Select(m) => self.model = m,
            Msg::Stop => {
                self.job = None;
                if let Some(t) = self.turns.last_mut() {
                    t.status = "Stopped".into()
                }
                return operation::focus("entry");
            }
            Msg::Clear => {
                self.job = None;
                self.turns.clear();
                self.copied = None;
                self.draft.clear();
                return operation::focus("entry");
            }
            Msg::Copy(i) => {
                if let Some(t) = self.turns.get(i) {
                    self.copied = Some(i);
                    return iced::clipboard::write(t.answer.clone());
                }
            }
            Msg::Quick(q) => {
                self.draft = q.into();
                return self.update(Msg::Send);
            }
            Msg::Send => {
                let q = self.draft.trim().to_owned();
                if self.job.is_some() || q.is_empty() {
                    return Task::none();
                }
                self.draft.clear();
                let mut answer = String::new();
                if q.starts_with('/') || q == "chat" {
                    answer = "Use ask chat in a terminal for interactive commands.".into()
                } else {
                    match Job::start(cli().args(["--private", "--model", &self.model, "--", &q])) {
                        Ok(j) => self.job = Some(j),
                        Err(e) => {
                            answer =
                                format!("Could not start ASK. Build the release CLI first. {e}")
                        }
                    }
                }
                self.turns.push(Turn {
                    q,
                    answer,
                    status: String::new(),
                    doc: vec![],
                });
                return Task::batch([operation::focus("entry"), operation::snap_to_end("feed")]);
            }
        }
        Task::none()
    }
    fn view(&self) -> Element<'_, Msg> {
        self.layout()
    }
}
