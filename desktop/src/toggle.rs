// Claim the overlay before reading PRIMARY. A second launch only requests dismissal.
use iced::futures::channel::oneshot;
use std::sync::Mutex;
use zbus::{blocking::Connection, fdo::RequestNameFlags};

const NAME: &str = "org.askdesktop.Selection";
const PATH: &str = "/org/askdesktop/Selection";
struct Overlay(Mutex<Option<oneshot::Sender<()>>>);

#[zbus::interface(name = "org.askdesktop.Selection")]
impl Overlay {
    fn dismiss(&self) {
        if let Some(tx) = self.0.lock().unwrap().take() {
            let _ = tx.send(());
        }
    }
}

pub fn claim(tx: oneshot::Sender<()>) -> zbus::Result<Option<Connection>> {
    let bus = zbus::blocking::connection::Builder::session()?
        .method_timeout(std::time::Duration::from_secs(2))
        .serve_at(PATH, Overlay(Mutex::new(Some(tx))))?
        .build()?;
    match bus.request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into()) {
        Ok(_) => Ok(Some(bus)),
        Err(zbus::Error::NameTaken) => {
            if let Err(e) = bus.call_method(Some(NAME), PATH, Some(NAME), "Dismiss", &()) {
                eprintln!("Could not dismiss existing ASK overlay: {e}");
            }
            Ok(None)
        }
        Err(e) => Err(e),
    }
}
