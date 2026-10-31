#!/usr/bin/env python3
"""Measure isolated X11 workers; never connect to the user's desktop display."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time

from benchmark_linux import summarize


def sample(pid):
    root = Path(f"/proc/{pid}")
    status = dict(line.split(":", 1) for line in (root / "status").read_text().splitlines())
    stat = (root / "stat").read_text().rsplit(")", 1)[1].split()
    io = dict(line.split(":", 1) for line in (root / "io").read_text().splitlines())
    return {"rss_kib": int(status["VmRSS"].split()[0]),
            "peak_rss_kib": int(status["VmHWM"].split()[0]),
            "threads": int(status["Threads"]), "fds": len(list((root / "fd").iterdir())),
            "cpu_ticks": int(stat[11]) + int(stat[12]),
            "io": {key: int(value) for key, value in io.items()}}


def stop(process):
    if process is not None and process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", action="append", required=True, metavar="LABEL=PATH")
    parser.add_argument("--probe", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--cycles", type=int, default=7)
    args = parser.parse_args()
    result = {"clock_ticks_per_second": os.sysconf("SC_CLK_TCK"), "results": {}}
    xvfb = None
    try:
        xvfb = subprocess.Popen(["Xvfb", "-displayfd", "1", "-screen", "0", "800x600x24", "-nolisten", "tcp"],
                                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        display = ":" + xvfb.stdout.readline().strip()
        if display == ":":
            raise RuntimeError("Xvfb did not provide a display")
        for entry in args.binary:
            label, binary = entry.split("=", 1)
            binary = str(Path(binary).resolve())
            values = []
            for cycle in range(args.cycles):
                worker = None
                with tempfile.TemporaryDirectory(prefix="espanso-worker-") as directory:
                    root = Path(directory)
                    for name in ("config/config", "config/match", "runtime", "packages"):
                        (root / name).mkdir(parents=True)
                    (root / "config/config/default.yml").write_text(
                        "show_notifications: false\nshow_icon: false\nbackend: inject\n")
                    (root / "config/match/base.yml").write_text(
                        'matches:\n  - trigger: "zztest"\n    replace: "expanded"\n')
                    env = dict(os.environ, DISPLAY=display, XDG_SESSION_TYPE="x11",
                               ESPANSO_CONFIG_DIR=str(root / "config"),
                               ESPANSO_RUNTIME_DIR=str(root / "runtime"),
                               ESPANSO_PACKAGE_DIR=str(root / "packages"))
                    env.pop("WAYLAND_DISPLAY", None)
                    env.pop("USE_EVDEV", None)
                    try:
                        with (root / "worker.log").open("w") as log:
                            start = time.perf_counter()
                            worker = subprocess.Popen([binary, "worker", "--start-reason", "manual_restart"],
                                                      env=env, stdout=log, stderr=log)
                            ipc = root / "runtime/espansoworkerv2.sock"
                            while not ipc.exists():
                                if worker.poll() is not None or time.perf_counter() - start > 15:
                                    raise RuntimeError((root / "worker.log").read_text())
                                time.sleep(0.002)
                            startup = (time.perf_counter() - start) * 1000
                            # IPC binding precedes engine initialization: startup is explicitly IPC-ready only.
                            time.sleep(1)
                            before = sample(worker.pid)
                            idle_start = time.perf_counter()
                            time.sleep(2)
                            after = sample(worker.pid)
                            idle_s = time.perf_counter() - idle_start
                            trial = {"startup_ipc_ready_ms": startup, "idle_before": before,
                                     "idle_after": after, "idle_interval_s": idle_s,
                                     "idle_cpu_percent": (after["cpu_ticks"] - before["cpu_ticks"]) /
                                     result["clock_ticks_per_second"] / idle_s * 100}
                            if cycle == 0:
                                load_start = time.perf_counter()
                                probe = subprocess.run([str(args.probe.resolve())], env=env,
                                                       capture_output=True, text=True, timeout=120)
                                trial["expansion_probe_exit"] = probe.returncode
                                trial["expansion_probe_stderr"] = probe.stderr
                                if probe.returncode == 0:
                                    trial["expansion_samples_ms"] = json.loads(probe.stdout)["samples_ms"]
                                    trial["expansion_summary"] = summarize(trial["expansion_samples_ms"])
                                loaded = sample(worker.pid)
                                load_s = time.perf_counter() - load_start
                                trial["after_workload"] = loaded
                                trial["workload_interval_s"] = load_s
                                trial["workload_cpu_percent"] = (loaded["cpu_ticks"] - after["cpu_ticks"]) / result["clock_ticks_per_second"] / load_s * 100
                                # Repeat commands on one connection and verify the process remains responsive.
                                with socket.socket(socket.AF_UNIX) as client:
                                    client.connect(str(ipc))
                                    burst_start = time.perf_counter()
                                    client.sendall(b'"ToggleRequest"\n' * 10000)
                                while (root / "worker.log").read_text().count("toggled enabled state") < 10000:
                                    if time.perf_counter() - burst_start > 30:
                                        raise RuntimeError("worker failed to process 10000 toggles")
                                    time.sleep(0.01)
                                trial["toggle_10000_completion_ms"] = (time.perf_counter() - burst_start) * 1000
                                trial["after_10000_toggles"] = sample(worker.pid)
                                trial["sustained_samples"] = []
                                sustained_start = time.perf_counter()
                                for batch in range(10):
                                    with socket.socket(socket.AF_UNIX) as client:
                                        client.connect(str(ipc))
                                        client.sendall(b'"ToggleRequest"\n' * 1000)
                                    time.sleep(1)
                                    trial["sustained_samples"].append(sample(worker.pid))
                                trial["sustained_interval_s"] = time.perf_counter() - sustained_start
                                trial["sustained_toggles_processed"] = (root / "worker.log").read_text().count("toggled enabled state") - 10000
                            start = time.perf_counter()
                            with socket.socket(socket.AF_UNIX) as client:
                                client.connect(str(ipc))
                                client.sendall(b'"Exit"\n')
                            trial["exit_code"] = worker.wait(timeout=10)
                            trial["shutdown_ms"] = (time.perf_counter() - start) * 1000
                            trial["socket_retained_after_exit"] = ipc.exists()
                            values.append(trial)
                    finally:
                        stop(worker)
                        args.output.parent.mkdir(parents=True, exist_ok=True)
                        (args.output.parent / f"worker-{label}-{cycle}.log").write_text((root / "worker.log").read_text())
            result["results"][label] = {"samples": values,
                "startup": summarize([trial["startup_ipc_ready_ms"] for trial in values]),
                "shutdown": summarize([trial["shutdown_ms"] for trial in values])}
            args.output.write_text(json.dumps(result, indent=2) + "\n")
            print(label, result["results"][label]["startup"], flush=True)
    finally:
        stop(xvfb)


if __name__ == "__main__":
    main()
