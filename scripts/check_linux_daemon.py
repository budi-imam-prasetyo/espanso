#!/usr/bin/env python3
"""Exercise daemon supervision on a private Xvfb display and temporary paths."""
import argparse
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import tempfile
import time

from benchmark_worker import stop


def running(pid):
    try:
        return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] != "Z"
    except FileNotFoundError:
        return False


def child_worker(pid):
    for task in Path(f"/proc/{pid}/task").glob("*/children"):
        try:
            children = task.read_text().split()
        except FileNotFoundError:
            continue
        for child in children:
            try:
                if b"\x00worker\x00" in Path(f"/proc/{child}/cmdline").read_bytes() and running(child):
                    return int(child)
            except FileNotFoundError:
                pass
    return None


def wait_for(predicate, description, timeout=15):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        value = predicate()
        if value:
            return value
        time.sleep(0.02)
    raise RuntimeError("timed out: " + description)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", action="append", required=True, metavar="LABEL=PATH")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    results = {}
    xvfb = subprocess.Popen(["Xvfb", "-displayfd", "1", "-screen", "0", "800x600x24", "-nolisten", "tcp"],
                            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    try:
        display = ":" + xvfb.stdout.readline().strip()
        assert display != ":", "Xvfb failed"
        for entry in args.binary:
            label, binary = entry.split("=", 1)
            binary = str(Path(binary).resolve())
            results[label] = {}
            for scenario in ("reload_shutdown", "parent_death"):
                with tempfile.TemporaryDirectory(prefix="espanso-daemon-check-") as directory:
                    root = Path(directory)
                    for name in ("config/config", "config/match", "runtime/kvs", "packages"):
                        (root / name).mkdir(parents=True)
                    (root / "config/config/default.yml").write_text("show_notifications: false\nshow_icon: false\n")
                    matches = root / "config/match/base.yml"
                    matches.write_text('matches:\n  - trigger: "zztest"\n    replace: "expanded"\n')
                    (root / "runtime/kvs/has_displayed_welcome").write_text("true")
                    env = dict(os.environ, DISPLAY=display, XDG_SESSION_TYPE="x11",
                               ESPANSO_CONFIG_DIR=str(root / "config"),
                               ESPANSO_RUNTIME_DIR=str(root / "runtime"),
                               ESPANSO_PACKAGE_DIR=str(root / "packages"))
                    env.pop("WAYLAND_DISPLAY", None)
                    env.pop("USE_EVDEV", None)
                    daemon = None
                    row = {}
                    try:
                        with (root / "daemon.log").open("w") as log:
                            daemon = subprocess.Popen([binary, "daemon"], env=env, stdout=log,
                                                      stderr=log, start_new_session=True)
                            old_pid = wait_for(lambda: child_worker(daemon.pid), "initial worker")
                            wait_for(lambda: (root / "runtime/espansoworkerv2.sock").exists(), "worker socket")
                            time.sleep(0.3)
                            assert running(old_pid) and daemon.poll() is None
                            row["initial_worker_pid"] = old_pid
                            if scenario == "reload_shutdown":
                                duplicate = subprocess.run([binary, "daemon"], env=env, capture_output=True,
                                                           text=True, timeout=10)
                                row["duplicate_daemon_exit"] = duplicate.returncode
                                assert duplicate.returncode == 1, duplicate.stderr
                                matches.write_text(matches.read_text() + "\n# reload regression\n")
                                new_pid = wait_for(lambda: (p if (p := child_worker(daemon.pid)) != old_pid else None),
                                                   "worker replaced after config change")
                                wait_for(lambda: not running(old_pid), "old worker cleanup")
                                wait_for(lambda: (root / "runtime/espansoworkerv2.sock").exists(), "replacement socket")
                                time.sleep(0.3)
                                row["replacement_worker_pid"] = new_pid
                                assert running(new_pid)
                                for _ in range(2):
                                    subprocess.run([binary, "cmd", "toggle"], env=env, check=True,
                                                   capture_output=True, timeout=10)
                                with socket.socket(socket.AF_UNIX) as client:
                                    client.connect(str(root / "runtime/espansoworkerv2.sock"))
                                    client.sendall(b'"ExitAllProcesses"\n')
                                row["daemon_exit"] = daemon.wait(timeout=10)
                                assert row["daemon_exit"] == 0
                                wait_for(lambda: not running(new_pid), "worker cleanup after normal shutdown")
                            else:
                                daemon.terminate()
                                row["daemon_exit"] = daemon.wait(timeout=10)
                                assert row["daemon_exit"] == -signal.SIGTERM
                                wait_for(lambda: not running(old_pid), "worker monitor detects daemon death", timeout=5)
                            row["passed"] = True
                            results[label][scenario] = row
                    finally:
                        # Only this harness's newly created process group is eligible for cleanup.
                        if daemon is not None:
                            try:
                                os.killpg(daemon.pid, signal.SIGTERM)
                            except ProcessLookupError:
                                pass
                            stop(daemon)
                        (args.output.parent / f"daemon-{label}-{scenario}.log").write_text((root / "daemon.log").read_text())
                    args.output.write_text(json.dumps(results, indent=2) + "\n")
            print(label, results[label], flush=True)
    finally:
        stop(xvfb)


if __name__ == "__main__":
    main()
