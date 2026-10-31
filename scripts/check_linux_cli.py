#!/usr/bin/env python3
"""Check invalid input, absent worker, and filesystem errors in private fixtures."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", action="append", required=True, metavar="LABEL=PATH")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--known-permission-panic", action="append", default=[], metavar="LABEL",
                        help="record the old permission panic for an explicitly named baseline")
    args = parser.parse_args()
    if os.geteuid() == 0:
        parser.error("permission checks must run as an unprivileged user")
    results = {}
    for entry in args.binary:
        label, binary = entry.split("=", 1)
        binary = str(Path(binary).resolve())
        with tempfile.TemporaryDirectory(prefix="espanso-cli-check-") as directory:
            root = Path(directory)
            for name in ("config/config", "config/match", "runtime", "packages"):
                (root / name).mkdir(parents=True)
            config = root / "config/config/default.yml"
            matches = root / "config/match/base.yml"
            config.write_text("show_notifications: false\n")
            valid_matches = 'matches:\n  - trigger: "zztest"\n    replace: "expanded"\n'
            matches.write_text(valid_matches)
            env = dict(os.environ, ESPANSO_CONFIG_DIR=str(root / "config"),
                       ESPANSO_RUNTIME_DIR=str(root / "runtime"),
                       ESPANSO_PACKAGE_DIR=str(root / "packages"))
            cases = {}

            def check(name, command, must_fail=True):
                completed = subprocess.run([binary, *command], env=env,
                                           capture_output=True, text=True, timeout=15)
                cases[name] = {"args": command, "exit_code": completed.returncode,
                               "stdout": completed.stdout, "stderr": completed.stderr}
                if must_fail:
                    assert completed.returncode != 0, (label, name, cases[name])
                assert completed.returncode >= 0, (label, name, "terminated by signal")
                if label in args.known_permission_panic and name == "unreadable_config":
                    assert completed.returncode == 101 and "panicked at" in completed.stderr
                else:
                    assert "panicked at" not in completed.stderr, (label, name, cases[name])

            check("unknown_command", ["audit-invalid-command"])
            check("missing_trigger", ["match", "exec"])
            check("empty_trigger", ["match", "exec", "--trigger", ""])
            check("missing_worker", ["cmd", "enable"])
            check("missing_worker_expansion", ["match", "exec", "--trigger", "zztest"])
            # Invalid match files are nonfatal diagnostics; preserve that behavior.
            matches.write_text("matches: [\n")
            check("malformed_match_yaml", ["match", "list", "--json"], must_fail=False)
            matches.write_text(valid_matches)
            config.chmod(0)
            try:
                check("unreadable_config", ["match", "list", "--json"])
            finally:
                config.chmod(0o600)
            results[label] = cases
    first = next(iter(results.values()))
    for label, cases in results.items():
        for name, value in cases.items():
            if name == "unreadable_config":
                if label not in args.known_permission_panic:
                    assert value["exit_code"] == 2, (label, name, results)
            else:
                assert value["exit_code"] == first[name]["exit_code"], (label, name, results)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(results, indent=2) + "\n")
    print({label: {name: case["exit_code"] for name, case in cases.items()}
           for label, cases in results.items()})


if __name__ == "__main__":
    main()
