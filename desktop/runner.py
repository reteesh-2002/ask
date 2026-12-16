import codecs
import os
import signal
import subprocess
import threading
import gi

gi.require_version("Gtk", "4.0")
from gi.repository import GLib


class Runner:
    def __init__(self, kill_timeout: float = 1.5) -> None:
        self._lock = threading.Lock()
        self._kill_timeout = kill_timeout
        self._running = False
        self._cancelling = False
        self._proc: subprocess.Popen[bytes] | None = None
        self._pgid: int | None = None
        self._done_event: threading.Event | None = None

    @property
    def running(self) -> bool:
        with self._lock:
            return self._running

    def _emit(self, cb, *args) -> None:
        if cb is not None:
            GLib.idle_add(lambda: (cb(*args), GLib.SOURCE_REMOVE)[1])

    def start(self, argv, on_text=None, on_status=None, on_done=None) -> bool:
        if isinstance(argv, (str, bytes)) or not argv:
            raise ValueError("argv must be a non-empty sequence of strings")
        cmd = [str(a) for a in argv]

        with self._lock:
            if self._running:
                return False
            self._running = True
            self._cancelling = False
            done_event = threading.Event()
            self._done_event = done_event

        self._emit(on_status, "starting")
        try:
            proc = subprocess.Popen(
                cmd,
                shell=False,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                start_new_session=True,
                bufsize=0,
            )
        except OSError as exc:
            with self._lock:
                self._running = False
                self._done_event = None
            self._emit(on_status, f"error: {exc}")
            self._emit(on_done, -1)
            return False

        with self._lock:
            self._proc = proc
            self._pgid = proc.pid

        self._emit(on_status, "running")
        threading.Thread(
            target=self._run_job,
            args=(proc, done_event, on_text, on_status, on_done),
            daemon=True,
        ).start()
        return True

    def _read_pipe(self, pipe, on_text) -> None:
        dec = codecs.getincrementaldecoder("utf-8")(errors="replace")
        fd = pipe.fileno()
        try:
            while True:
                chunk = os.read(fd, 4096)
                if not chunk:
                    break
                text = dec.decode(chunk, False)
                if text:
                    self._emit(on_text, text)
            tail = dec.decode(b"", True)
            if tail:
                self._emit(on_text, tail)
        finally:
            pipe.close()

    def _run_job(self, proc, done_event, on_text, on_status, on_done) -> None:
        t_out = threading.Thread(target=self._read_pipe, args=(proc.stdout, on_text), daemon=True)
        t_err = threading.Thread(target=self._read_pipe, args=(proc.stderr, on_status), daemon=True)
        t_out.start()
        t_err.start()
        t_out.join()
        t_err.join()

        rc = proc.wait()
        with self._lock:
            done_event.set()
            cancelled = self._cancelling
            self._proc = None
            self._pgid = None
            self._done_event = None
            self._running = False
            self._cancelling = False

        self._emit(on_status, "cancelled" if cancelled else f"exited ({rc})")
        self._emit(on_done, rc)

    def _kill_pg(self, pgid: int, sig: int) -> None:
        if pgid > 0 and pgid != os.getpgrp():
            try:
                os.killpg(pgid, sig)
            except ProcessLookupError:
                pass

    def cancel(self) -> bool:
        with self._lock:
            if not self._running or self._proc is None or self._pgid is None:
                return False
            if self._cancelling:
                return True
            self._cancelling = True
            pgid = self._pgid
            done_event = self._done_event

        self._kill_pg(pgid, signal.SIGTERM)
        threading.Thread(
            target=self._escalate,
            args=(pgid, done_event),
            daemon=True,
        ).start()
        return True

    def _escalate(self, pgid: int, done_event: threading.Event | None) -> None:
        if done_event is None or done_event.wait(self._kill_timeout):
            return
        with self._lock:
            if not done_event.is_set() and self._pgid == pgid:
                self._kill_pg(pgid, signal.SIGKILL)
