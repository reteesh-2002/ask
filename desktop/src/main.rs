#[path = "../../src/actions.rs"]
mod actions;
mod batch;
mod confirmation;
#[path = "../../src/folder_intent.rs"]
mod folder_intent;
mod manage;
mod transfer;
mod trash;
mod viewer;
use std::time::Instant;
#[path = "../../src/files.rs"]
mod files;
#[path = "../../src/intent.rs"]
#[allow(dead_code)]
mod intent;
#[path = "../../src/rank.rs"]
mod rank;
#[path = "../../src/sanitize.rs"]
mod sanitize;
#[path = "../../src/search.rs"]
mod search;
#[path = "../../src/tools.rs"]
#[allow(dead_code)]
mod tools;
use sanitize::clean;
#[path = "../../src/document.rs"]
#[allow(dead_code)]
mod document;
mod job;
mod palette;
mod review;
mod selection;
mod toggle;
mod tray;
mod ui;
use iced::{
    Element, Subscription, Task,
    widget::{markdown, operation},
};
use job::{Job, cli};
use palette::Ink;
use std::time::Duration;

fn overlay() -> bool {
    std::env::args().nth(1).as_deref() == Some("--selection")
}
fn main() -> iced::Result {
    use iced::futures::{FutureExt, channel::oneshot};
    let (tx, rx) = oneshot::channel();
    let _owner = if overlay() {
        match toggle::claim(tx) {
            Ok(Some(bus)) => Some(bus),
            Ok(None) => return Ok(()),
            Err(e) => {
                eprintln!("ASK shortcut toggle unavailable: {e}");
                if matches!(e, zbus::Error::MethodError(..) | zbus::Error::FDO(..)) {
                    return Ok(());
                }
                None
            }
        }
    } else {
        None
    };
    let dismiss = rx.shared();
    iced::application(
        move || {
            let (app, start) = App::new();
            let close = Task::perform(dismiss.clone(), |result| {
                if result.is_ok() {
                    Msg::Dismiss
                } else {
                    Msg::Ignore
                }
            });
            (app, Task::batch([start, close]))
        },
        App::update,
        App::view,
    )
    .title(if overlay() { "ASK · Assistant" } else { "Ask" })
    .theme(|s: &App| s.ink.theme())
    .window(iced::window::Settings {
        size: if overlay() {
            iced::Size::new(690., 510.)
        } else {
            iced::Size::new(1060., 760.)
        },
        position: iced::window::Position::Centered,
        resizable: !overlay(),
        min_size: Some(iced::Size::new(520., 480.)),
        ..Default::default()
    })
    .subscription(App::subscription)
    .run()
}

struct FileJob {
    rx: std::sync::mpsc::Receiver<(Option<files::Search>, String)>,
    // Dropping the receiver invalidates this scan, including any queued answer.
    _active: std::sync::Arc<()>,
}

struct App {
    manage: manage::State,
    action_id: u64,
    preparing: Option<std::sync::mpsc::Receiver<Result<actions::Pending, String>>>,
    pending: Option<actions::Pending>,
    committing: bool,
    tray: tray::Tray,
    settings_open: bool,
    tray_error: bool,
    topic: tools::Topic,
    cursor: Option<usize>,
    search: Option<files::Search>,
    file_job: Option<FileJob>,
    cached: Option<(String, String, String)>,
    started: std::time::Instant,
    words: usize,
    speed: &'static str,
    reading: bool,
    capture_id: u64,
    selection: Option<Result<String, String>>,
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
    reviewing: bool,
    original: Option<String>,
}
struct Turn {
    q: String,
    answer: String,
    status: String,
    doc: Vec<markdown::Item>,
}
#[derive(Debug, Clone)]
enum Msg {
    Navigate(bool),
    ForgetFile(files::ResultId),
    Resize(bool),
    Theme,
    Settings,
    ToggleTray,
    FindFiles(bool),
    Tick,
    Edit(String),
    Select(String),
    Send,
    Quick(&'static str),
    Stop,
    Clear,
    Copy(usize),
    CopyDraft,
    Review,
    UseDraft,
    UndoDraft,
    Attach,
    Detach,
    Suggest(&'static str),
    SelectionReady(u64, Result<String, String>),
    Back,
    Speed(&'static str),
    Ignore,
    Escape,
    Dismiss,
    Omit(u64, usize),
    FolderDone(u64, String, Option<manage::Folder>),
    Decide(u64, bool),
    Created(u64, String),
}

impl App {
    fn reset_draft(&mut self) {
        self.words = self
            .selection
            .as_ref()
            .and_then(|s| s.as_ref().ok())
            .map_or(0, |s| s.split_whitespace().count());
        self.reviewing = false;
        self.turns.clear();
        self.cached = None;
        self.copied = None;
        self.draft.clear();
    }
    fn revision(&self) -> Option<(&str, &str)> {
        if self.job.is_some() || std::env::args().nth(1).as_deref() == Some("--files") {
            return None;
        }
        let t = self.turns.last()?;
        let (q, answer, status) = self.cached.as_ref()?;
        if q != &t.q
            || answer != &t.answer
            || ["incomplete", "limit reached", "truncated", "stopped"]
                .iter()
                .any(|s| status.to_lowercase().contains(s))
        {
            return None;
        }
        review::change(self.selection.as_ref()?.as_ref().ok()?, answer)
    }
    fn new() -> (Self, Task<Msg>) {
        let file_mode = std::env::args().nth(1).as_deref() == Some("--files");
        let stdin_mode = std::env::args().nth(1).as_deref() == Some("--stdin");
        let reading = file_mode || stdin_mode;
        let capture = if reading {
            let (tx, rx) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let _ = tx.send(if stdin_mode {
                    selection::piped(std::io::stdin())
                } else {
                    selection::paths(std::env::args().skip(2))
                });
            });
            Task::perform(
                async move {
                    rx.await
                        .unwrap_or_else(|_| Err("Selection reader stopped.".into()))
                },
                |result| Msg::SelectionReady(0, result),
            )
        } else {
            Task::none()
        };
        (
            Self {
                manage: Default::default(),
                action_id: 0,
                preparing: None,
                pending: None,
                committing: false,
                tray: Default::default(),
                settings_open: false,
                tray_error: false,
                topic: Default::default(),
                cursor: None,
                search: None,
                file_job: None,
                started: std::time::Instant::now(),
                words: 0,
                cached: None,
                speed: "Balanced",
                reading,
                capture_id: 0,
                selection: None,
                compact: overlay(),
                ink: Ink::load().unwrap_or_else(Ink::neutral),
                models: vec!["auto".into()],
                model: "auto".into(),
                draft: String::new(),
                turns: vec![],
                job: None,
                inventory: None,
                tick: 0,
                copied: None,
                reviewing: false,
                original: None,
            },
            Task::batch([operation::focus("entry"), capture]),
        )
    }
    fn subscription(&self) -> Subscription<Msg> {
        let palette = iced::time::every(Duration::from_millis(700)).map(|_| Msg::Theme);
        let palette = Subscription::batch([
            iced::event::listen_with(|e, _, _| match e {
                iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                    ..
                }) => Some(Msg::Escape),
                iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(key),
                    modifiers,
                    ..
                }) if modifiers.is_empty() => match key {
                    iced::keyboard::key::Named::ArrowDown => Some(Msg::Navigate(true)),
                    iced::keyboard::key::Named::ArrowUp => Some(Msg::Navigate(false)),
                    _ => None,
                },
                _ => None,
            }),
            palette,
            iced::window::resize_events().map(|(_, size)| Msg::Resize(size.height < 625.)),
        ]);
        if self.manage.working.is_some()
            || self.preparing.is_some()
            || self.file_job.is_some()
            || self.inventory.is_some()
            || self.job.is_some()
        {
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
            Msg::FolderDone(id, text, folder) => {
                if id == self.action_id {
                    self.manage.folder = folder;
                }
                return self.update(Msg::Created(id, text));
            }
            Msg::Omit(id, index) => {
                if id == self.action_id {
                    self.manage.omit(index);
                    self.action_id = self.action_id.wrapping_add(1);
                }
            }
            Msg::Decide(id, approve) => {
                if id != self.action_id {
                    return Task::none();
                }
                if self.manage.pending.is_some() {
                    if !approve || self.manage.pending.as_ref().is_some_and(|p| p.expired()) {
                        self.manage.cancel();
                        return self
                            .update(Msg::Created(id, "Cancelled or expired. No changes.".into()));
                    }
                    if self.manage.start() {
                        self.committing = true;
                        if let Some(t) = self.turns.last_mut() {
                            t.status = "Checking result…".into();
                        }
                    } else {
                        return self.update(Msg::Created(id, "Approval expired.".into()));
                    }
                    return Task::none();
                }
                let Some(mut action) = self.pending.take() else {
                    return Task::none();
                };
                if !approve || action.expired(Instant::now()) {
                    let reason = if approve {
                        "Approval expired. Ask again."
                    } else {
                        "Cancelled."
                    };
                    return self.update(Msg::Created(id, reason.into()));
                }
                self.committing = true;
                let (tx, rx) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let result = action.resolve(true, Instant::now()).unwrap_or_else(|e| e);
                    let folder = action
                        .receipt
                        .map(|identity| manage::Folder(action.path().into(), identity));
                    let _ = tx.send((result, folder));
                });
                return Task::perform(
                    async move {
                        rx.await.unwrap_or_else(|_| {
                            ("Check Downloads to verify the result.".into(), None)
                        })
                    },
                    move |(s, f)| Msg::FolderDone(id, s, f),
                );
            }
            Msg::Created(id, text) => {
                if id != self.action_id {
                    return Task::none();
                }
                self.committing = false;
                if let Some(t) = self.turns.last_mut() {
                    t.answer = clean(&text);
                    t.status = "Local action".into()
                }
                return Task::batch([operation::focus("entry"), operation::snap_to_end("feed")]);
            }
            Msg::Escape if self.pending.is_some() || self.manage.pending.is_some() => {
                return self.update(Msg::Decide(self.action_id, false));
            }
            Msg::Dismiss => {
                self.pending = None;
                self.preparing = None;
                self.job = None;
                self.inventory = None;
                return iced::exit();
            }
            Msg::Escape
                if self.job.is_some() || self.file_job.is_some() || self.preparing.is_some() =>
            {
                return self.update(Msg::Stop);
            }
            Msg::Escape if self.settings_open => {
                self.settings_open = false;
                return operation::focus("entry");
            }
            Msg::Escape if self.reading => return self.update(Msg::Detach),
            Msg::Escape if overlay() => return iced::exit(),
            Msg::Suggest(prompt) => {
                self.draft = prompt.into();
                return operation::focus("entry").chain(operation::move_cursor_to_end("entry"));
            }
            Msg::Attach => {
                if self.reading
                    || self.selection.is_some()
                    || !self.turns.is_empty()
                    || self.job.is_some()
                {
                    return Task::none();
                }
                self.capture_id = self.capture_id.wrapping_add(1);
                let id = self.capture_id;
                self.reading = true;
                let (tx, rx) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let _ = tx.send(selection::read());
                });
                return Task::perform(
                    async move {
                        rx.await
                            .unwrap_or_else(|_| Err("Selection unavailable.".into()))
                    },
                    move |r| Msg::SelectionReady(id, r),
                );
            }
            Msg::Detach => {
                self.capture_id = self.capture_id.wrapping_add(1);
                self.selection = None;
                self.reading = false;
                self.cached = None;
                self.original = None;
                self.words = 0;
                return operation::focus("entry");
            }
            Msg::SelectionReady(id, result) => {
                if self.reading && id == self.capture_id {
                    self.reading = false;
                    self.words = result.as_ref().map_or(0, |s| s.split_whitespace().count());
                    self.selection = Some(result);
                    return operation::focus("entry");
                }
            }
            Msg::Escape | Msg::Ignore => {}
            Msg::Settings => {
                self.settings_open = !self.settings_open;
                if self.settings_open && self.inventory.is_none() && self.models.len() == 1 {
                    self.inventory = Job::start(cli().arg("models")).ok();
                }
            }
            Msg::ToggleTray => {
                let value = if tray::enabled() { "off" } else { "on" };
                self.tray_error = !cli()
                    .args(["settings", "tray", value])
                    .output()
                    .is_ok_and(|o| o.status.success());
                self.tray.refresh();
            }
            Msg::Theme => {
                if self.manage.pending.as_ref().is_some_and(|p| p.expired()) {
                    return self.update(Msg::Decide(self.action_id, false));
                }
                if self.tray.refresh() {
                    return self.update(Msg::Dismiss);
                }
                if self
                    .pending
                    .as_ref()
                    .is_some_and(|p| p.expired(Instant::now()))
                {
                    self.pending = None;
                    return self.update(Msg::Created(
                        self.action_id,
                        "Approval expired. Ask again.".into(),
                    ));
                }
                if let Some(ink) = Ink::load() {
                    self.ink = ink
                }
            }
            Msg::Tick => {
                if let Some(text) = self.manage.poll() {
                    self.search = None;
                    self.cursor = None;
                    return self.update(Msg::Created(self.action_id, text));
                }
                self.tick = self.tick.wrapping_add(1);
                if let Some(rx) = &self.preparing {
                    let result = match rx.try_recv() {
                        Ok(result) => Some(result),
                        Err(std::sync::mpsc::TryRecvError::Empty) => None,
                        Err(_) => Some(Err("Could not prepare action.".into())),
                    };
                    if let Some(v) = result {
                        self.preparing = None;
                        match v {
                            Ok(p) => self.pending = Some(p),
                            Err(e) => return self.update(Msg::Created(self.action_id, e)),
                        }
                    }
                }
                if let Some(FileJob { rx, .. }) = &self.file_job {
                    let result = match rx.try_recv() {
                        Ok(r) => Some(r),
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            Some((None, "File reader stopped.".into()))
                        }
                        Err(_) => None,
                    };
                    if let Some((state, answer)) = result {
                        self.file_job = None;
                        self.cursor = state
                            .as_ref()
                            .filter(|s| clean(&s.display()) == answer && s.detail(0).is_some())
                            .map(|_| 0);
                        self.search = state;
                        if let Some(t) = self.turns.last_mut() {
                            t.answer = answer;
                            t.status = "Local files · no inference".into();
                        }
                        return operation::snap_to_end("feed").chain(operation::focus("entry"));
                    }
                }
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
                        if self.selection.is_some()
                            && j.succeeded
                            && !turn.status.starts_with("Local file ·")
                            && !turn.answer.is_empty()
                            && turn.answer.len() <= 262144
                        {
                            self.cached =
                                Some((turn.q.clone(), turn.answer.clone(), turn.status.clone()));
                        }
                        if turn.answer.is_empty() {
                            turn.answer = if turn.status.is_empty() {
                                "No response received.".into()
                            } else {
                                std::mem::take(&mut turn.status)
                            };
                        }
                        if self.selection.is_none()
                            && !turn.answer.starts_with("Measured over")
                            && !turn.answer.contains("Largest group ·")
                            && !matches!(turn.q.as_str(), "stats" | "inventory" | "topmem")
                        {
                            turn.doc = markdown::parse(&turn.answer).collect();
                        }
                        self.job = None;
                    }
                    if (changed || done) && !(self.selection.is_some() && self.turns.len() == 1) {
                        return operation::snap_to_end("feed");
                    }
                }
            }
            Msg::ForgetFile(id) => {
                if let Some(s) = self.search.as_mut() {
                    s.forget(id);
                }
                return operation::focus("entry");
            }
            Msg::Navigate(down) => {
                if self.draft.is_empty()
                    && !self.settings_open
                    && let (Some(i), Some(search)) = (self.cursor, &self.search)
                {
                    let next = if down { i + 1 } else { i.saturating_sub(1) };
                    if search.detail(next).is_some() {
                        self.cursor = Some(next);
                        return operation::focus("entry");
                    }
                }
            }
            Msg::Edit(s) => self.draft = s.chars().take(4000).collect(),
            Msg::Select(m) => {
                if self.job.is_none() {
                    self.cached = None;
                    self.model = m
                }
            }
            Msg::Stop => {
                self.preparing = None;
                self.file_job = None;
                self.pending = None;
                self.job = None;
                if let Some(t) = self.turns.last_mut() {
                    t.status = "Stopped".into()
                }
                return operation::focus("entry");
            }
            Msg::Speed(speed) => {
                self.cached = None;
                self.speed = speed
            }
            Msg::FindFiles(related) => {
                self.draft = if related {
                    "related in files: "
                } else {
                    "find in these files: "
                }
                .into();
                return operation::focus("entry").chain(operation::move_cursor_to_end("entry"));
            }
            Msg::Review => {
                self.reviewing = !self.reviewing && self.revision().is_some();
            }
            Msg::UseDraft => {
                if self.reviewing && self.revision().is_some() {
                    let answer = self.turns.last().unwrap().answer.clone();
                    self.original = self.selection.replace(Ok(answer)).and_then(Result::ok);
                    self.reset_draft();
                }
            }
            Msg::UndoDraft => {
                if self.job.is_none()
                    && let Some(old) = self.original.take()
                {
                    self.selection = Some(Ok(old));
                    self.reset_draft();
                }
            }
            Msg::Back => {
                self.reviewing = false;
                if self.job.is_none() {
                    self.turns.clear();
                    self.copied = None;
                }
            }
            Msg::Clear if self.committing => return Task::none(),
            Msg::Clear => {
                self.manage = Default::default();
                self.capture_id = self.capture_id.wrapping_add(1);
                self.reviewing = false;
                self.original = None;
                self.action_id = self.action_id.wrapping_add(1);
                self.pending = None;
                self.preparing = None;
                self.committing = false;
                self.topic = Default::default();
                self.cursor = None;
                self.search = None;
                self.file_job = None;
                self.job = None;
                self.turns.clear();
                self.reading = false;
                self.cached = None;
                self.selection = None;
                self.copied = None;
                self.draft.clear();
                return operation::focus("entry");
            }
            Msg::CopyDraft => {
                if self.original.is_some()
                    && let Some(Ok(value)) = &self.selection
                {
                    return iced::clipboard::write(value.clone());
                }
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
                self.reviewing = false;
                let q = self.draft.trim().to_owned();
                if self.committing
                    || self.manage.pending.is_some()
                    || self.preparing.is_some()
                    || self.file_job.is_some()
                    || self.reading
                    || matches!(self.selection, Some(Err(_)))
                    || self.job.is_some()
                    || q.eq_ignore_ascii_case("Translate to") && self.selection.is_some()
                    || q.is_empty()
                {
                    return Task::none();
                }
                self.cursor = None;
                if self.pending.take().is_some()
                    && let Some(t) = self.turns.last_mut()
                {
                    t.answer = "Cancelled.".into();
                    t.status.clear()
                }
                self.draft.clear();
                if self.selection.is_none()
                    && let Some(request) = self.manage.request(&q, self.search.as_ref())
                {
                    self.cached = None;
                    self.action_id = self.action_id.wrapping_add(1);
                    let answer = match request {
                        Ok(action) => {
                            self.manage.pending = Some(manage::Proposal {
                                action,
                                started: Instant::now(),
                            });
                            String::new()
                        }
                        Err(e) => clean(&e),
                    };
                    self.turns.push(Turn {
                        q,
                        answer,
                        status: "Local files".into(),
                        doc: vec![],
                    });
                    return operation::snap_to_end("feed").chain(operation::focus("entry"));
                }
                if let Some((prompt, answer, status)) = &self.cached
                    && *prompt == q
                {
                    self.turns.push(Turn {
                        q,
                        answer: answer.clone(),
                        status: format!("Reused in this session · {status}"),
                        doc: vec![],
                    });
                    return operation::snap_to_end("feed");
                }
                self.cached = None;
                let mut answer = String::new();
                let routed = if self.selection.is_none() {
                    self.topic.route(&q)
                } else {
                    &q
                };
                let discovery = matches!(tools::parse(routed, None), Some(tools::Tool::Find(_)))
                    && !routed.to_ascii_lowercase().starts_with("find in ");
                if (self.selection.is_none() || discovery)
                    && files::handles(routed, self.search.as_ref())
                {
                    if discovery && self.selection.take().is_some() {
                        self.original = None;
                        self.words = 0;
                        self.capture_id = self.capture_id.wrapping_add(1);
                    }
                    let mut state = self.search.take();
                    let (tx, rx) = std::sync::mpsc::channel();
                    let active = std::sync::Arc::new(());
                    let scan = std::sync::Arc::downgrade(&active);
                    let prompt = routed.to_string();
                    std::thread::spawn(move || {
                        let text = clean(&files::turn(&mut state, &prompt, &|| {
                            scan.upgrade().is_none()
                        }));
                        let _ = tx.send((state, text));
                    });
                    self.file_job = Some(FileJob {
                        rx,
                        _active: active,
                    });
                    self.turns.push(Turn {
                        q,
                        answer,
                        status: "Checking local files… · Esc to cancel".into(),
                        doc: vec![],
                    });
                    return operation::snap_to_end("feed");
                }
                self.cursor = None;
                if self.selection.is_none()
                    && let Some(request) = folder_intent::parse(routed)
                {
                    self.action_id = self.action_id.wrapping_add(1);
                    let (tx, rx) = std::sync::mpsc::channel();
                    let request = request.map(str::to_owned);
                    std::thread::spawn(move || {
                        let proposal = request.and_then(|name| {
                            actions::Pending::new(&actions::downloads()?, &name, Instant::now())
                        });
                        let _ = tx.send(proposal);
                    });
                    self.preparing = Some(rx);
                    self.turns.push(Turn {
                        q,
                        answer,
                        status: "Checking destination…".into(),
                        doc: vec![],
                    });
                    return operation::snap_to_end("feed");
                }
                self.search = None;
                if q.starts_with('/') || q == "chat" {
                    answer = "Use ask chat in a terminal for interactive commands.".into()
                } else {
                    let mut cmd = cli();
                    cmd.args(["--private", "--model", &self.model]);
                    let input = self.selection.as_ref().and_then(|s| s.as_deref().ok());
                    if input.is_some() {
                        if std::env::args().nth(1).as_deref() == Some("--files") {
                            cmd.env("ASK_FILE_SELECTION", "1");
                        }
                        cmd.args([
                            "--no-context",
                            "--selection",
                            "--speed",
                            &self.speed.to_lowercase(),
                        ]);
                    }
                    cmd.args(["--", routed]);
                    match Job::with_input(&mut cmd, input) {
                        Ok(j) => {
                            self.started = std::time::Instant::now();
                            self.job = Some(j)
                        }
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
                if self.selection.is_some() && self.turns.len() == 1 {
                    return operation::focus("entry");
                }
                return Task::batch([operation::focus("entry"), operation::snap_to_end("feed")]);
            }
        }
        Task::none()
    }
    fn view(&self) -> Element<'_, Msg> {
        self.layout()
    }
}

#[test]
fn reuse_is_scoped_to_selection() {
    let (mut app, _) = App::new();
    app.selection = Some(Ok("local fixture".into()));
    let entry = || {
        Some((
            "Summarize".into(),
            "summary".into(),
            "source excerpts".into(),
        ))
    };
    app.cached = entry();
    let _ = app.update(Msg::Quick("Summarize"));
    assert!(app.job.is_none());
    assert_eq!(app.turns[0].answer, "summary");
    let _ = app.update(Msg::Speed("Deep"));
    assert!(app.cached.is_none());
    app.cached = entry();
    let _ = app.update(Msg::Select("test".into()));
    assert!(app.cached.is_none());
    app.cached = entry();
    let _ = app.update(Msg::Clear);
    assert!(app.cached.is_none());
    assert!(app.selection.is_none());
}

#[test]
fn desktop_forgets_search_and_pending_results() {
    let (mut app, _) = App::new();
    let _ = app.update(Msg::Quick("find Cargo.toml"));
    for _ in 0..200 {
        let _ = app.update(Msg::Tick);
        if app.file_job.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(app.search.is_some());
    assert!(app.turns[0].answer.contains("Cargo.toml"));
    let _ = app.update(Msg::Quick("show the first one"));
    let _ = app.update(Msg::Clear);
    let _ = app.update(Msg::Tick);
    assert!(app.search.is_none() && app.file_job.is_none() && app.turns.is_empty());
}

#[test]
fn folder_dialog_rejects_stale_clicks() {
    let root = std::env::temp_dir().join(format!("ask-dialog-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let (mut app, _) = App::new();
    app.action_id = 42;
    app.pending = Some(actions::Pending::new(&root, "Demo", Instant::now()).unwrap());
    let _ = app.update(Msg::Decide(41, true));
    assert!(app.pending.is_some());
    let _ = app.update(Msg::Escape);
    assert!(app.pending.is_none());
    let _ = app.update(Msg::Decide(42, true));
    assert!(!app.committing);
    app.pending = Some(actions::Pending::new(&root, "Demo", Instant::now()).unwrap());
    let _ = app.update(Msg::Clear);
    assert!(app.pending.is_none());
    assert!(!root.join("Demo").exists());
    std::fs::remove_dir(&root).unwrap();
}

#[test]
fn review_requires_confirmation_and_clear_forgets() {
    let (mut app, _) = App::new();
    app.selection = Some(Ok("old".into()));
    app.cached = Some(("Rewrite".into(), "new".into(), "done".into()));
    let _ = app.update(Msg::Quick("Rewrite"));
    let _ = app.update(Msg::UseDraft);
    assert_eq!(app.selection, Some(Ok("old".into())));
    let _ = app.update(Msg::Review);
    let _ = app.update(Msg::UseDraft);
    assert_eq!(app.selection, Some(Ok("new".into())));
    let _ = app.update(Msg::UndoDraft);
    assert_eq!(app.selection, Some(Ok("old".into())));
    let _ = app.update(Msg::Clear);
    assert!(app.original.is_none() && app.selection.is_none());
}

#[test]
fn normal_entry_keeps_draft_and_ignores_stale_context() {
    let (mut app, _) = App::new();
    assert!(app.inventory.is_none() && !app.reading && app.selection.is_none());
    let _ = app.update(Msg::Suggest("Find my resumes in Documents"));
    assert!(app.turns.is_empty() && app.job.is_none() && app.file_job.is_none());
    app.reading = true;
    let _ = app.update(Msg::SelectionReady(0, Err("unavailable".into())));
    assert!(matches!(app.selection, Some(Err(_))));
    let _ = app.update(Msg::Detach);
    app.reading = true;
    let _ = app.update(Msg::SelectionReady(0, Ok("old selection".into())));
    assert!(app.selection.is_none() && app.reading);
    let _ = app.update(Msg::SelectionReady(1, Ok("fresh text".into())));
    assert_eq!(app.words, 2);
    let _ = app.update(Msg::Detach);
    assert_eq!(app.draft, "Find my resumes in Documents");
    assert!(app.selection.is_none() && app.cached.is_none());
}

#[test]
fn cancelled_search_cannot_replace_new_results() {
    let (mut app, _) = App::new();
    let (tx, rx) = std::sync::mpsc::channel();
    let active = std::sync::Arc::new(());
    let scan = std::sync::Arc::downgrade(&active);
    app.file_job = Some(FileJob {
        rx,
        _active: active,
    });
    let _ = app.update(Msg::Stop);
    assert!(scan.upgrade().is_none());
    app.selection = Some(Ok("PRIVATE highlighted words".into()));
    let _ = app.update(Msg::Quick("find Cargo.toml"));
    assert!(app.file_job.is_some() && app.selection.is_none() && app.job.is_none());
    assert!(tx.send((None, "obsolete".into())).is_err());
    for _ in 0..200 {
        let _ = app.update(Msg::Tick);
        if app.file_job.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(app.cursor, Some(0));
    assert!(app.turns.last().unwrap().answer.contains("Cargo.toml"));
    let _ = app.update(Msg::Clear);
    assert!(app.cursor.is_none());
}
