#!/usr/bin/env python3
"""ASK-031B: Serial CLI benchmark for ask (dry-run default, explicit --live)."""

import argparse
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request

MODELS = ("granite3.1-moe:1b", "qwen3:1.7b", "auto")
PS_URL = "http://127.0.0.1:11434/api/ps"

CASUAL = (
    "Say hi in five words.",
    "Name three common citrus fruits.",
    "Why is the sky blue?",
    "Give one tip for sleeping well.",
    "What does a compass point to?",
    "Suggest a quick weekday breakfast.",
    "How many minutes in three hours?",
    "Define the word serendipity briefly.",
    "Name two planets with rings.",
    "Write a one-line coffee pun.",
)

TECHNICAL = (
    "Explain TCP vs UDP briefly.",
    "What is HTTP status 429?",
    "Difference between stack and heap?",
    "What does git rebase do?",
    "Explain SQL inner join concisely.",
    "What is O(log n) binary search?",
    "Purpose of a TLS handshake?",
    "What is a Python generator?",
    "Explain Rust ownership in one sentence.",
    "Difference between process and thread?",
)


def poll_idle(ps_url: str, timeout: float, interval: float = 0.5) -> tuple[bool, str]:
    deadline = time.monotonic() + timeout
    reason = "timeout"
    while True:
        try:
            with urllib.request.urlopen(ps_url, timeout=2.0) as resp:
                data = json.loads(resp.read().decode("utf-8"))
            models = data.get("models")
            if isinstance(models, list) and not models:
                return True, ""
            names = [m.get("name", "?") for m in (models or []) if isinstance(m, dict)]
            reason = f"busy:{names}"
        except (urllib.error.URLError, TimeoutError, ValueError, OSError) as exc:
            reason = f"ps_error:{exc}"
        if time.monotonic() >= deadline:
            return False, reason
        time.sleep(interval)


def run_one(
    bin_path: str,
    model: str,
    category: str,
    prompt: str,
    live: bool,
    ps_url: str,
    timeout: float,
    poll_timeout: float,
) -> dict:
    cmd = [bin_path, "--profile", "balanced", "--threads", "2", "--model", model, prompt]
    base = {"mode": "live" if live else "dry", "model": model, "category": category, "prompt": prompt}
    if not live:
        return {**base, "ok": True, "elapsed_ms": 0.0, "cmd": cmd}

    idle, reason = poll_idle(ps_url, poll_timeout)
    if not idle:
        return {**base, "ok": False, "aborted": True, "elapsed_ms": 0.0, "error": reason}

    env = os.environ.copy()
    env["ASK_AUTOSTART"] = "0"
    env["ASK_BENCH"] = "1"
    t0 = time.monotonic()
    try:
        proc = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=timeout, check=False)
        elapsed_ms = round((time.monotonic() - t0) * 1000.0, 2)
        ok = proc.returncode == 0
        return {
            **base,
            "ok": ok,
            "exit_code": proc.returncode,
            "elapsed_ms": elapsed_ms,
            "metrics": next((json.loads(line[11:]) for line in proc.stderr.splitlines() if line.startswith("ASK_METRIC ")), None),
            "answer_chars": len(proc.stdout),
            "answer": proc.stdout.strip(),
            "error": "" if ok else proc.stderr.strip() or f"exit_{proc.returncode}",
        }
    except (subprocess.TimeoutExpired, OSError) as exc:
        elapsed_ms = round((time.monotonic() - t0) * 1000.0, 2)
        return {**base, "ok": False, "exit_code": None, "elapsed_ms": elapsed_ms, "error": str(exc)}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description="Benchmark ask CLI serially (dry-run by default).")
    ap.add_argument("--live", action="store_true", help="Execute live runs against target/release/ask.")
    ap.add_argument("--bin", default="target/release/ask", help="Path to ask binary.")

    ap.add_argument("--timeout", type=float, default=60.0, help="Per-prompt CLI timeout seconds.")
    ap.add_argument("--poll-timeout", type=float, default=5.0, help="Idle poll timeout seconds.")
    args = ap.parse_args(argv)

    prompts = [("casual", q) for q in CASUAL] + [("technical", q) for q in TECHNICAL]
    failures = 0
    for i, (category, prompt) in enumerate(prompts):
        for model in MODELS[i%3:]+MODELS[:i%3]:
            rec = run_one(args.bin, model, category, prompt, args.live, PS_URL, args.timeout, args.poll_timeout)
            print(json.dumps(rec, ensure_ascii=False), flush=True)
            if rec.get("aborted"):
                return 2
            if not rec.get("ok"):
                failures += 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
