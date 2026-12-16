"""Run under xvfb-run with a release build. No Ollama server needed."""
import os
import subprocess
import tempfile
import time
from pathlib import Path
import ask
from ask import GLib, Gtk, Gio


def wait(condition):
    deadline = time.monotonic() + 5
    while not condition():
        assert time.monotonic() < deadline, "GUI timed out"
        GLib.MainContext.default().iteration(False)
        time.sleep(.001)


with tempfile.TemporaryDirectory() as root:
    os.chdir(root)
    os.environ.update(HOME=root, XDG_CONFIG_HOME=root, PATH=root, ASK_AUTOSTART="0")
    Path("note.txt").touch()
    Path("curl").write_text("""#!/bin/sh
case "$*" in
 *api/ps*) echo '{"models":[]}' ;;
 *tags*) echo '{"models":[{"name":"granite3.1-moe:1b"},{"name":"qwen3:1.7b"}]}' ;;
 *)
 /usr/bin/cat >/dev/null
 if [ -f slow ]; then echo '{"response":"wait","done":false}'; exec /usr/bin/sleep 10; fi
 if [ -f broken ]; then exit 7; fi
 echo '{"response":"OK","message":{"content":"OK"},"done":true,"eval_count":1}'
 ;;
esac
""")
    Path("curl").chmod(0o700)
    app = Gtk.Application(application_id="local.ask.Test", flags=Gio.ApplicationFlags.NON_UNIQUE)
    app.register(None)
    window = ask.Window(app)
    window.present()
    wait(lambda: window.models.get_n_items() >= 3)
    print(next(l for l in Path("/proc/self/status").read_text().splitlines() if l.startswith("VmRSS")))
    for q in ["find note.txt", "find missing", "find .txt", "find note", "find x",
              "open ask-missing-fixture", "app ask-missing-fixture", "models",
              "hello", "hi", "explain CSS", "debug failed script", "yes", "what is Rust",
              "write python code", "--help", "list ideas", "hello again", "how are you", "bye"]:
        cli = subprocess.run(ask.argv("auto", q), capture_output=True, text=True,
                             stdin=subprocess.DEVNULL, timeout=4)
        window.send(q)
        wait(window.go.get_sensitive)
        assert cli.stdout.strip() and window.answer == cli.stdout, (q, cli, window.answer)
        if q == "hello":
            assert "OK" in window.answer
        window.clear()
    Path("broken").touch()
    window.send("hello")
    wait(window.go.get_sensitive)
    assert window.meta.get_text() == "Request incomplete"
    Path("slow").touch()
    window.send("hello")
    wait(lambda: "wait" in window.answer)
    window.cancel()
    wait(window.go.get_sensitive)
    assert window.meta.get_text() == "Cancelled"
    window.clear()
    assert not window.feed.get_first_child()
    window.close()
    print("20 CLI/GTK matches, disconnect, stop and clear passed")
