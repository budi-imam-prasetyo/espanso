#!/usr/bin/env python3
"""Check CLI/session/removal contracts with private config and no input access."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    binary = str(args.binary.resolve())
    results = []
    repository = Path(__file__).resolve().parent.parent
    workspace = tomllib.loads((repository / 'Cargo.toml').read_text())
    assert 'espanso-automation' not in workspace['workspace']['members']
    results.append({'name': 'automation workspace member removed', 'status': 'PASS'})
    for crate in ('espanso', 'espanso-detect', 'espanso-inject', 'espanso-clipboard', 'espanso-info'):
        manifest = tomllib.loads((repository / crate / 'Cargo.toml').read_text())
        assert 'wayland' not in manifest.get('features', {})
        assert 'espanso-automation' not in manifest.get('dependencies', {})
    results.append({'name': 'Wayland is unconditional and automation dependency removed', 'status': 'PASS'})
    for crate in ('espanso-detect', 'espanso-inject', 'espanso-clipboard', 'espanso-info'):
        assert not (repository / crate / 'src/x11').exists()
    results.append({'name': 'standalone X11 backend sources removed', 'status': 'PASS'})
    with tempfile.TemporaryDirectory(prefix='espanso-wayland-contract-') as directory:
        root = Path(directory)
        for name in ('config/config', 'config/match', 'runtime', 'packages'):
            (root / name).mkdir(parents=True)
        (root / 'config/config/default.yml').write_text('show_notifications: false\nshow_icon: false\n')
        matches = root / 'config/match/base.yml'
        env = dict(os.environ, ESPANSO_CONFIG_DIR=str(root / 'config'),
                   ESPANSO_RUNTIME_DIR=str(root / 'runtime'), ESPANSO_PACKAGE_DIR=str(root / 'packages'))

        def run(command, environment=None):
            return subprocess.run([binary, *command], env=environment or env,
                                  capture_output=True, text=True, timeout=10)

        def passed(name):
            results.append({'name': name, 'status': 'PASS'})

        p = run(['--help'])
        assert p.returncode == 0 and 'automation' not in p.stdout
        passed('help has no automation command')
        p = run(['automation', 'doctor'])
        assert p.returncode != 0
        passed('removed automation CLI is unavailable')

        # Start commands are tested ONLY in explicitly rejected sessions. No
        # Wayland worker is launched and no /dev/input or uinput device is used.
        for session in ('x11', 'headless'):
            isolated = dict(env)
            isolated.pop('WAYLAND_DISPLAY', None)
            isolated.pop('WAYLAND_SOCKET', None)
            isolated.pop('XDG_SESSION_TYPE', None)
            if session == 'x11':
                isolated['XDG_SESSION_TYPE'] = 'x11'
                # Stale/inherited Wayland state must not bypass explicit X11.
                isolated['WAYLAND_DISPLAY'] = 'not-a-real-wayland-display'
            for command in ('launcher', 'daemon', 'worker'):
                p = run([command], isolated)
                assert p.returncode == 2 and 'requires a Wayland session' in p.stderr
                passed(f'{command} rejects {session} before initialization')

        fixtures = [
            {'trigger': ':plain', 'replace': 'hello'},
            {'trigger': ':unicode', 'replace': 'Halo dunia 🙂'},
            {'regex': ':r(?P<name>[a-z]+)', 'replace': 'Hi {{name}}'},
            {'trigger': ':dynamic', 'replace': '{{value}}',
             'vars': [{'name': 'value', 'type': 'echo', 'params': {'echo': 'example'}}]},
            {'trigger': ':form', 'form': 'Name [[name]]'},
        ]
        matches.write_text(json.dumps({'matches': fixtures}, ensure_ascii=False))
        p = run(['match', 'list', '--json'])
        assert p.returncode == 0 and len(json.loads(p.stdout)) == len(fixtures)
        passed('plain, Unicode, regex, variable and form configs load')

        secret = 'PRIVATE_AUTOMATION_FIXTURE'
        for actions in ([{'type': 'text', 'value': secret}], None):
            matches.write_text(json.dumps({'matches': [{'trigger': ':old', 'actions': actions}]}))
            p = run(['match', 'list', '--json'])
            assert 'actions have been removed' in p.stderr
            assert secret not in p.stdout + p.stderr
            assert p.returncode == 2 and not p.stdout.strip()
            passed('removed actions diagnosed without payload echo' + (' (null)' if actions is None else ''))

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps({'passed': len(results), 'failed': 0, 'tests': results}, indent=2) + '\n')
    print(f'{len(results)} Wayland-only contract checks passed')


if __name__ == '__main__':
    main()
