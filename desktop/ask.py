#!/usr/bin/env python3
"""ASK GTK preview. Every request is a fresh, non-interactive CLI invocation."""
import os
import sys
from pathlib import Path

# Keep the preview lightweight on CPU-only machines. Respect explicit overrides.
os.environ.setdefault("GDK_DISABLE", "gl,vulkan")
os.environ.setdefault("GSK_RENDERER", "cairo")

import gi
gi.require_version("Gtk", "4.0")
from gi.repository import Gtk, Gdk, GLib, Gio
from runner import Runner

HERE = Path(__file__).resolve().parent
BIN = HERE.parent / "target/release/ask"


def styled(widget, css):
    widget.add_css_class(css)
    return widget


def label(text, css):
    return styled(Gtk.Label(label=text, xalign=0, wrap=True), css)


def column(spacing=8):
    return Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=spacing)


def row(spacing=10):
    return Gtk.Box(spacing=spacing)


def button(text, css, cb):
    b = styled(Gtk.Button(label=text), css)
    b.connect("clicked", cb)
    return b


def argv(model, text):
    # Never allow entry text to become an option or a command string for a shell.
    return [str(BIN), "--private", "--model", model, "--", text]


class Window(Gtk.ApplicationWindow):
    def __init__(self, app):
        super().__init__(application=app, title="ASK · Local assistant")
        self.set_default_size(880, 640)
        provider = Gtk.CssProvider()
        provider.load_from_path(str(HERE / "theme.css"))
        Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), provider, 600)
        self.job = Runner()
        self.inventory = Runner()
        self.connect("close-request", self.close_jobs)
        shell = column(0)
        self.set_child(shell)
        bar = styled(row(), "bar")
        shell.append(bar)
        bar.append(label("›_", "mark"))
        bar.append(label("ASK", "brand"))
        subtitle = label("Local assistant", "sub")
        subtitle.set_hexpand(True)
        bar.append(subtitle)
        self.models = Gtk.StringList.new(["auto"])
        self.select = Gtk.DropDown(model=self.models)
        self.select.set_tooltip_text("Local model")
        bar.append(self.select)
        self.clear_button = button("Clear", "quiet", self.clear)
        bar.append(self.clear_button)
        self.stack = Gtk.Stack(vexpand=True)
        shell.append(self.stack)
        welcome = column(14)
        welcome.set_halign(Gtk.Align.CENTER)
        welcome.set_valign(Gtk.Align.CENTER)
        welcome.append(label("ON THIS DEVICE", "eyebrow"))
        welcome.append(label("What would you like to check?", "hero"))
        welcome.append(label("Start with a local reading, or ask a question using Ollama.", "sub"))
        tiles = column(8)
        tiles.set_margin_top(12)
        for title, note, request in [
            ("System overview", "RAM, disk, battery and uptime", "stats"),
            ("Memory by process", "See which groups are using RAM", "topmem"),
            ("Model inventory", "Installed models and residency", "inventory"),
        ]:
            b = button("", "tile", lambda _, q=request: self.send(q))
            line = row(14)
            info = column(3)
            info.set_hexpand(True)
            info.append(label(title, "tile-title"))
            info.append(label(note, "sub"))
            line.append(info)
            line.append(label("↗", "mark"))
            b.set_child(line)
            tiles.append(b)
        welcome.append(tiles)
        self.stack.add_named(welcome, "home")
        self.scroll = Gtk.ScrolledWindow()
        self.scroll.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
        self.feed = column(16)
        self.feed.set_margin_start(32)
        self.feed.set_margin_end(32)
        self.feed.set_margin_top(22)
        self.feed.set_margin_bottom(22)
        self.scroll.set_child(self.feed)
        self.stack.add_named(self.scroll, "chat")
        footer = styled(column(9), "footer")
        shell.append(footer)
        self.meta = label("Each question is independent · No transcript saved", "meta")
        self.meta.set_ellipsize(3)
        footer.append(self.meta)
        controls = row()
        footer.append(controls)
        self.entry = styled(Gtk.Entry(hexpand=True, placeholder_text="Ask a question or type a local command…"), "composer")
        self.entry.set_max_length(4000)
        self.entry.connect("activate", lambda _: self.send(self.entry.get_text()))
        controls.append(self.entry)
        self.stop = button("Stop", "stop", self.cancel)
        self.go = button("Send", "primary", lambda _: self.send(self.entry.get_text()))
        controls.append(self.stop)
        controls.append(self.go)
        self.busy(False)
        self.entry.grab_focus()
        self.model_text = ""
        self.inventory.start([str(BIN), "models"], self.collect_models, None, self.fill_models)

    def collect_models(self, text):
        self.model_text += text

    def fill_models(self, rc):
        if rc == 0:
            for name in self.model_text.splitlines():
                if name.strip():
                    self.models.append(name.strip())

    def busy(self, value):
        for item in [self.go, self.select, self.clear_button]:
            item.set_sensitive(not value)
        self.stop.set_sensitive(value)

    def clear(self, *_):
        while self.feed.get_first_child():
            self.feed.remove(self.feed.get_first_child())
        self.stack.set_visible_child_name("home")
        self.meta.set_text("Cleared · No transcript saved")
        self.entry.grab_focus()

    def send(self, q):
        q = q.strip()
        if not q or not self.go.get_sensitive():
            return
        self.entry.set_text("")
        self.stack.set_visible_child_name("chat")
        self.busy(True)
        self.cancelled = False
        self.answer = ""
        self.status = ""
        prompt = label(q, "user")
        prompt.set_halign(Gtk.Align.END)
        self.feed.append(prompt)
        message = styled(column(), "message")
        message.append(label("ASK", "eyebrow"))
        self.result = label("Working…", "response")
        self.result.set_selectable(True)
        message.append(self.result)
        self.feed.append(message)
        model = self.select.get_selected_item().get_string()
        if q.startswith("/") or q == "chat":
            self.append("Interactive chat commands require the terminal. Use ask chat.")
            self.done(0)
            return
        self.job.start(argv(model,q), self.append, self.progress, self.done)

    def append(self, text):
        self.answer += text
        self.result.set_text(self.answer)
        GLib.idle_add(self.scroll_to_end)

    def scroll_to_end(self):
        adj = self.scroll.get_vadjustment()
        adj.set_value(adj.get_upper())

    def progress(self, text):
        if text not in ("running","starting","cancelled") and not text.startswith("exited ("):
            self.status += text
        self.meta.set_text(self.status.strip().splitlines()[-1] if self.status.strip() else "Working locally…")

    def done(self, code):
        if self.cancelled:
            self.result.set_text((self.answer + "\nStopped.").strip())
            self.meta.set_text("Cancelled")
        elif code or not self.answer:
            detail = self.status.strip() or "No response. Check the local CLI build."
            self.result.set_text((self.answer + "\n" + detail).strip())
            self.meta.set_text("Request incomplete")
        else:
            self.meta.set_text(self.status.strip().splitlines()[-1] if self.status.strip() else "Local result · No generation")
        self.busy(False)
        self.entry.grab_focus()

    def cancel(self, *_):
        self.cancelled = self.job.cancel()

    def close_jobs(self, *_):
        self.job.cancel()
        self.inventory.cancel()
        return False


def main():
    app = Gtk.Application(application_id="local.ask.Preview", flags=Gio.ApplicationFlags.NON_UNIQUE)
    app.connect("activate", lambda app: Window(app).present())
    return app.run(sys.argv)


if __name__ == "__main__":
    sys.exit(main())
