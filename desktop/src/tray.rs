use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::{ObjectPath, Value},
};
type Props = HashMap<&'static str, Value<'static>>;
type Layout = (i32, Props, Vec<Value<'static>>);

struct Menu(Arc<AtomicBool>);
fn quit_props() -> Props {
    HashMap::from([
        ("label", Value::from("Quit ASK")),
        ("enabled", Value::from(true)),
        ("visible", Value::from(true)),
    ])
}
#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Menu {
    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }
    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }
    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }
    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        vec![]
    }
    #[zbus(out_args("revision", "layout"))]
    fn get_layout(&self, parent: i32, depth: i32, _names: Vec<String>) -> (u32, Layout) {
        let quit: Layout = (1, quit_props(), vec![]);
        if parent == 1 {
            return (1, quit);
        }
        let children = if depth == 0 {
            vec![]
        } else {
            vec![Value::new(quit)]
        };
        (
            1,
            (
                0,
                HashMap::from([("children-display", Value::from("submenu"))]),
                children,
            ),
        )
    }
    fn get_group_properties(&self, ids: Vec<i32>, _names: Vec<String>) -> Vec<(i32, Props)> {
        if ids.is_empty() || ids.contains(&1) {
            vec![(1, quit_props())]
        } else {
            vec![]
        }
    }
    fn about_to_show(&self, _id: i32) -> bool {
        false
    }
    fn event(&self, id: i32, event: &str, _data: Value<'_>, _time: u32) {
        if id == 1 && event == "clicked" {
            self.0.store(true, Ordering::Release)
        }
    }
}
struct Icon;
#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Icon {
    #[zbus(property)]
    fn category(&self) -> &str {
        "ApplicationStatus"
    }
    #[zbus(property)]
    fn id(&self) -> &str {
        "ask-desktop"
    }
    #[zbus(property)]
    fn title(&self) -> &str {
        "ASK"
    }
    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }
    #[zbus(property)]
    fn window_id(&self) -> u32 {
        0
    }
    #[zbus(property)]
    fn icon_name(&self) -> &str {
        ""
    }
    #[zbus(property)]
    fn icon_pixmap(&self) -> Vec<(i32, i32, Vec<u8>)> {
        let mut pixels = Vec::new();
        for y in 0i32..32 {
            for x in 0i32..32 {
                let dx = (2 * x - 31).abs();
                let inside = (3..29).contains(&y)
                    && ((dx - y).abs() <= 3 || (20..24).contains(&y) && dx <= y);
                pixels.extend_from_slice(&[if inside { 255 } else { 0 }, 245, 245, 245]);
            }
        }
        vec![(32, 32, pixels)]
    }
    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn menu(&self) -> ObjectPath<'static> {
        ObjectPath::from_static_str_unchecked("/Menu")
    }
}

fn register(quit: Arc<AtomicBool>) -> zbus::Result<Connection> {
    let name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
    let bus = zbus::blocking::connection::Builder::session()?
        .name(name.as_str())?
        .serve_at("/StatusNotifierItem", Icon)?
        .serve_at("/Menu", Menu(quit))?
        .build()?;
    Proxy::new(
        &bus,
        "org.kde.StatusNotifierWatcher",
        "/StatusNotifierWatcher",
        "org.kde.StatusNotifierWatcher",
    )?
    .call::<_, _, ()>("RegisterStatusNotifierItem", &(name.as_str(),))?;
    Ok(bus)
}

pub fn enabled() -> bool {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|p| std::path::PathBuf::from(p).join(".config")))
        .and_then(|p| std::fs::read_to_string(p.join("ask/tray")).ok())
        .is_none_or(|s| s.trim() == "on")
}
#[derive(Default)]
pub struct Tray {
    worker: Option<mpsc::Sender<()>>,
    quit: Arc<AtomicBool>,
}
impl Tray {
    pub fn refresh(&mut self) -> bool {
        if !enabled() {
            self.worker = None
        } else if self.worker.is_none() {
            let (tx, rx) = mpsc::channel();
            self.worker = Some(tx);
            let quit = self.quit.clone();
            std::thread::spawn(move || {
                loop {
                    match register(quit.clone()) {
                        Ok(bus) => {
                            let _ = rx.recv();
                            drop(bus);
                            break;
                        }
                        Err(_)
                            if rx.recv_timeout(Duration::from_secs(8))
                                == Err(mpsc::RecvTimeoutError::Timeout) =>
                        {
                            continue;
                        }
                        Err(_) => break,
                    }
                }
            });
        }
        self.quit.load(Ordering::Acquire)
    }
}
