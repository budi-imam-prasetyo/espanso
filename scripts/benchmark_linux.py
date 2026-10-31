#!/usr/bin/env python3
"""Compare release binaries without touching the user's Espanso configuration."""
import argparse
import json
import os
from pathlib import Path
import random
import statistics
import subprocess
import tempfile
import time


def summarize(samples):
    ordered = sorted(samples)
    return {
        "n": len(samples), "median_ms": statistics.median(samples),
        "p95_ms": ordered[min(len(ordered) - 1, int(len(ordered) * 0.95))],
        "min_ms": ordered[0], "max_ms": ordered[-1],
        "stdev_ms": statistics.stdev(samples) if len(samples) > 1 else 0,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", action="append", required=True, metavar="LABEL=PATH")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--runs", type=int, default=61)
    args = parser.parse_args()
    if args.runs < 2:
        parser.error("--runs must be at least 2")
    binaries = {label: str(Path(path).resolve()) for label, path in
                (entry.split("=", 1) for entry in args.binary)}
    result = {"binaries": binaries, "cache": "warm OS cache; no cache eviction",
              "seed": 42, "workloads": {}, "resources": {}}
    with tempfile.TemporaryDirectory(prefix="espanso-benchmark-") as directory:
        root = Path(directory)
        for name in ("config/config", "config/match", "runtime", "packages"):
            (root / name).mkdir(parents=True)
        (root / "config/config/default.yml").write_text("show_notifications: false\n")
        (root / "config/match/base.yml").write_text("matches:\n" + "".join(
            f'  - trigger: ":audit{i:04}"\n    replace: "Linux benchmark {i}"\n'
            for i in range(1000)))
        env = dict(os.environ, ESPANSO_CONFIG_DIR=str(root / "config"),
                   ESPANSO_RUNTIME_DIR=str(root / "runtime"),
                   ESPANSO_PACKAGE_DIR=str(root / "packages"))
        workloads = {"version": ["--version"], "help": ["--help"],
                     "list_1000": ["match", "list", "--json"]}
        rng = random.Random(42)
        for workload, command in workloads.items():
            measurements = {label: [] for label in binaries}
            outputs = {}
            for label, binary in binaries.items():
                for _ in range(3):
                    completed = subprocess.run([binary, *command], env=env,
                                               capture_output=True, check=True, timeout=30)
                outputs[label] = completed.stdout.decode()
            if workload == "list_1000":
                decoded = [json.loads(output) for output in outputs.values()]
                assert all(len(entries) == 1000 for entries in decoded)
                assert all(entries == decoded[0] for entries in decoded)
            for _ in range(args.runs):
                order = list(binaries)
                rng.shuffle(order)
                for label in order:
                    start = time.perf_counter_ns()
                    subprocess.run([binaries[label], *command], env=env,
                                   stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                   check=True, timeout=30)
                    measurements[label].append((time.perf_counter_ns() - start) / 1e6)
            result["workloads"][workload] = {
                label: {"samples_ms": samples, **summarize(samples)}
                for label, samples in measurements.items()}
            for label, binary in binaries.items():
                resources = []
                for _ in range(11):
                    completed = subprocess.run([
                        "/usr/bin/time", "-f",
                        '{"user_s":%U,"system_s":%S,"max_rss_kib":%M,"inputs":%I,"outputs":%O,"voluntary_switches":%w,"involuntary_switches":%c}',
                        binary, *command], env=env, stdout=subprocess.DEVNULL,
                        stderr=subprocess.PIPE, check=True, timeout=30)
                    resources.append(json.loads(completed.stderr.decode().splitlines()[-1]))
                result["resources"].setdefault(workload, {})[label] = resources
    result["binary_bytes"] = {label: Path(binary).stat().st_size for label, binary in binaries.items()}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    for name, values in result["workloads"].items():
        print(name, {label: round(value["median_ms"], 3) for label, value in values.items()})


if __name__ == "__main__":
    main()
