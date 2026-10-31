#!/usr/bin/env python3
"""Native keyboard contract tests and warm GUI latency samples in PRIVATE Xvfb.

Requires Xvfb, PySide6, libX11 and libXtst; never uses the desktop DISPLAY.
No captured/typed text is written to the results file.
"""
import argparse
import ctypes as C
import fcntl
import json
import os
from pathlib import Path
import re
import signal
import shutil
import statistics
import subprocess
import sys
import tempfile
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--samples', type=int, default=31)
    args = parser.parse_args()
    binary = str(args.binary.resolve())
    result = {'display': 'private Xvfb', 'tests': [], 'benchmarks': {},
              'clock': 'perf_counter_ns', 'warmup': 3,
              'limitations': ['Xvfb/Qt, not physical hardware or Wayland',
                              'Visible latency includes CLI startup, Qt event processing and ~1ms observer polling',
                              'Warm filesystem caches; no cold-cache claim']}
    xvfb = subprocess.Popen(['Xvfb', '-displayfd', '1', '-screen', '0', '800x600x24',
                             '-nolisten', 'tcp'], stdout=subprocess.PIPE,
                            stderr=subprocess.DEVNULL, text=True)
    display = None
    children = []
    try:
        number = xvfb.stdout.readline().strip()
        assert number.isdecimal(), 'Xvfb did not start'
        os.environ.update(DISPLAY=':' + number, XDG_SESSION_TYPE='x11', QT_QPA_PLATFORM='xcb')
        os.environ.pop('WAYLAND_DISPLAY', None)
        from PySide6.QtWidgets import QApplication, QWidget, QLineEdit, QVBoxLayout
        from PySide6.QtCore import qVersion
        app = QApplication([])
        result['qt_version'] = qVersion()
        target, other = QWidget(), QWidget()
        layout = QVBoxLayout(target)
        first, second = QLineEdit(), QLineEdit()
        layout.addWidget(first)
        layout.addWidget(second)
        target.show()
        other.show()
        x = C.CDLL('libX11.so.6')
        xt = C.CDLL('libXtst.so.6')
        x.XOpenDisplay.argtypes, x.XOpenDisplay.restype = [C.c_char_p], C.c_void_p
        x.XCloseDisplay.argtypes = [C.c_void_p]
        x.XSync.argtypes = [C.c_void_p, C.c_int]
        x.XSetInputFocus.argtypes = [C.c_void_p, C.c_ulong, C.c_int, C.c_ulong]
        x.XQueryKeymap.argtypes = [C.c_void_p, C.c_void_p]
        x.XKeysymToKeycode.argtypes, x.XKeysymToKeycode.restype = [C.c_void_p, C.c_ulong], C.c_ubyte
        xt.XTestFakeKeyEvent.argtypes = [C.c_void_p, C.c_uint, C.c_int, C.c_ulong]
        display = x.XOpenDisplay(None)
        assert display
        control = x.XKeysymToKeycode(display, 0xffe3)
        external = x.XKeysymToKeycode(display, ord('a'))
        # Xvfb lazily installs the XTEST keyboard's map on its first fake event
        # (a genuine XkbNewKeyboardNotify). Initialize this private test device
        # before establishing the target context, just as test hardware setup.
        # Production correctly cancels a job if its established map changes.
        shift = x.XKeysymToKeycode(display, 0xffe1)
        xt.XTestFakeKeyEvent(display, shift, 0, 0)
        x.XSync(display, 0)
        result['xtest_fixture_initialized_before_jobs'] = True

        def pump():
            app.processEvents()
            time.sleep(0.001)

        def held(code):
            keys = (C.c_ubyte * 32)()
            x.XQueryKeymap(display, keys)
            return bool(keys[code // 8] & (1 << (code % 8)))

        def wait_for(condition, timeout=5):
            deadline = time.monotonic() + timeout
            while not condition():
                assert time.monotonic() < deadline, 'condition timed out'
                pump()

        def focus(widget):
            widget.activateWindow()
            widget.raise_()
            x.XSetInputFocus(display, int(widget.winId()), 1, 0)
            x.XSync(display, 0)
            for _ in range(10):
                pump()

        def reset():
            focus(target)
            first.clear()
            second.clear()
            first.setFocus()
            pump()

        with tempfile.TemporaryDirectory(prefix='espanso-automation-') as directory:
            root = Path(directory)
            for name in ('config/config', 'config/match', 'runtime', 'packages'):
                (root / name).mkdir(parents=True)
            (root / 'config/config/default.yml').write_text('show_icon: false\nshow_notifications: false\n')
            (root / 'config/match/base.yml').write_text('matches: []\n')
            env = dict(os.environ, ESPANSO_CONFIG_DIR=str(root / 'config'),
                       ESPANSO_RUNTIME_DIR=str(root / 'runtime'), ESPANSO_PACKAGE_DIR=str(root / 'packages'))
            env.pop('USE_EVDEV', None)

            def start(actions, options=(), command='run', env_override=None):
                # Unique documents allow an overlap test while the first command is running.
                path = root / f'actions-{len(children)}.json'
                path.write_text(json.dumps({'actions': actions}))
                p = subprocess.Popen([binary, 'automation', command, '--file', str(path), *options],
                                     env=dict(env, **(env_override or {})), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
                children.append(p)
                return p

            def finish(p, expected=0):
                wait_for(lambda: p.poll() is not None, 15)
                stdout, stderr = p.communicate()
                assert p.returncode == expected, f'exit {p.returncode}, expected {expected}: {stderr}'
                return stdout, stderr

            def passed(name):
                result['tests'].append({'name': name, 'status': 'PASS'})

            reset()
            app.clipboard().setText('private-fixture-clipboard')
            workflow = [{'type': 'text', 'value': 'Hello'}, {'type': 'key', 'key': 'Tab'},
                        {'type': 'text', 'value': 'World'}, {'type': 'shortcut', 'keys': ['Ctrl', 'A']},
                        {'type': 'text', 'value': 'Done'}]
            finish(start(workflow))
            pump()
            assert (first.text(), second.text()) == ('Hello', 'Done')
            passed('native text, Tab, Ctrl+A, uppercase Shift and deterministic sequencing')
            assert app.clipboard().text() == 'private-fixture-clipboard'
            passed('text and navigation automation leave the private clipboard unchanged')
            reset()
            finish(start([{'type': 'repeat', 'count': 3, 'actions': [{'type': 'text', 'value': 'ab'}]},
                          {'type': 'key', 'key': 'Backspace'}]))
            pump()
            assert first.text() == 'ababa'
            passed('bounded repeat and Backspace')
            reset()
            finish(start([{'type': 'text', 'value': 'prefix'}, {'type': 'text', 'value': '\U0001f642'}]), 2)
            assert first.text() == ''
            passed('unmapped Unicode rejected before any input')

            holding = [{'type': 'key_down', 'key': 'Ctrl'}, {'type': 'delay', 'milliseconds': 2000},
                       {'type': 'key_up', 'key': 'Ctrl'}]
            for scenario in ('interrupt', 'timeout', 'focus', 'physical', 'layout'):
                reset()
                if scenario == 'layout' and not shutil.which('setxkbmap'):
                    result['tests'].append({'name': 'layout cancellation', 'status': 'NOT RUN', 'reason': 'setxkbmap unavailable'})
                    continue
                p = start(holding, ['--timeout', '300'] if scenario == 'timeout' else [])
                wait_for(lambda: held(control))
                try:
                    if scenario == 'interrupt':
                        p.send_signal(signal.SIGINT)
                    elif scenario == 'focus':
                        focus(other)
                    elif scenario == 'physical':
                        xt.XTestFakeKeyEvent(display, external, 1, 0)
                        x.XSync(display, 0)
                    elif scenario == 'layout':
                        subprocess.run(['setxkbmap', '-layout', 'de'], env=env,
                                       capture_output=True, check=True, timeout=5)
                    finish(p, 2)
                    assert not held(control), 'modifier remained down'
                    if scenario == 'physical':
                        assert held(external), 'automation released a key it did not own'
                finally:
                    if scenario == 'physical':
                        xt.XTestFakeKeyEvent(display, external, 0, 0)
                        x.XSync(display, 0)
                    elif scenario == 'layout':
                        subprocess.run(['setxkbmap', '-layout', 'us'], env=env,
                                       capture_output=True, check=True, timeout=5)
                passed(f'{scenario}: cancellation releases own modifier')

            focus(other)
            p = start(holding)
            wait_for(lambda: held(control))
            other.close()
            finish(p, 2)
            assert not held(control)
            passed('target closure cancels and releases own modifier')

            reset()
            p = start(holding)
            wait_for(lambda: held(control))
            with (root / 'runtime/espanso-worker.lock').open('r+') as worker_lock:
                try:
                    fcntl.flock(worker_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError:
                    passed('worker restart lock held throughout automation')
                else:
                    raise AssertionError('worker could start during automation')
            _, error = finish(start([{'type': 'text', 'value': 'blocked'}]), 2)
            assert 'overlapping' in error
            p.send_signal(signal.SIGINT)
            finish(p, 2)
            passed('overlapping CLI execution rejected')
            with (root / 'runtime/espanso-worker.lock').open('w') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                _, error = finish(start([{'type': 'text', 'value': 'blocked'}]), 2)
                assert 'recursion' in error
            passed('active worker lock prevents injected-trigger recursion')
            secret = 'DO_NOT_LOG_TEST_SECRET'
            out, error = finish(start([{'type': 'key', 'key': secret}], command='check'), 2)
            assert secret not in out + error
            passed('invalid action diagnostic does not echo input')
            fifo = root / 'not-a-document'
            os.mkfifo(fifo)
            p = subprocess.Popen([binary, 'automation', 'check', '--file', str(fifo)], env=env,
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            children.append(p)
            _, error = finish(p, 2)
            assert 'regular file' in error
            passed('FIFO document rejected without blocking')
            lock_path = root / 'runtime/automation.lock'
            lock_path.chmod(0o644)
            _, error = finish(start([{'type': 'text', 'value': 'blocked'}]), 2)
            assert 'private' in error
            lock_path.chmod(0o600)
            passed('unsafe lock permissions rejected')
            lock_path.unlink()
            lock_path.symlink_to(root / 'outside-lock')
            finish(start([{'type': 'text', 'value': 'blocked'}]), 2)
            assert not (root / 'outside-lock').exists()
            lock_path.unlink()
            passed('symlink lock rejected without creating its target')
            (root / 'config/match/base.yml').write_text(json.dumps({'matches': [
                {'trigger': ':named', 'actions': [{'type': 'text', 'value': 'named'}]}]}))
            reset()
            p = subprocess.Popen([binary, 'automation', 'run', '--trigger', ':named'], env=env,
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            children.append(p)
            finish(p)
            pump()
            assert first.text() == 'named'
            passed('named action match loaded and executed from default config')
            _, error = finish(start([{'type': 'key', 'key': 'Tab'}], ['--backend', 'x11'],
                                    env_override={'XDG_SESSION_TYPE': 'wayland'}), 2)
            assert 'Wayland focus' in error
            passed('X11 backend rejected under Wayland before injection')
            _, error = finish(start([{'type': 'key', 'key': 'Tab'}], ['--backend', 'portal']), 2)
            assert 'follow-focus' in error
            passed('portal follow-focus acknowledgement required before connection')
            (root / 'worker').write_text('from pathlib import Path\nimport time\nPath("worker-ready").touch()\ntime.sleep(60)\n')
            fake_worker = subprocess.Popen(['espanso-fixture', 'worker'], executable=sys.executable,
                                           cwd=root, env=dict(env, DISPLAY=':999996'),
                                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            children.append(fake_worker)
            try:
                wait_for(lambda: (root / 'worker-ready').exists())
                _, error = finish(start([{'type': 'key', 'key': 'Tab'}],
                                        ['--backend', 'portal', '--follow-focus'],
                                        env_override={'DBUS_SESSION_BUS_ADDRESS': 'unix:path=' + str(root / 'no-bus')}), 2)
                assert 'worker' in error
                passed('portal backend refuses other-display workers even in an X11 environment')
            finally:
                fake_worker.terminate()
                fake_worker.wait(timeout=5)

            for size in (10, 1000):
                samples = []
                value = 'a' * size
                for index in range(args.samples + 3):
                    reset()
                    begin = time.perf_counter_ns()
                    p = start([{'type': 'text', 'value': value}])
                    wait_for(lambda: first.text() == value or p.poll() is not None, 15)
                    app.processEvents()
                    visible_us = (time.perf_counter_ns() - begin) / 1000
                    stdout, _ = finish(p)
                    pump()
                    assert first.text() == value, 'lost or duplicate text'
                    match = re.search(r'execution=(\d+) us, input submission=(\d+) us', stdout)
                    assert match
                    if index >= 3:
                        samples.append({'visible_including_cli_us': visible_us,
                                        'execution_us': int(match[1]), 'input_submission_us': int(match[2])})
                summary = {}
                for metric in samples[0]:
                    values = sorted(sample[metric] for sample in samples)
                    summary[metric] = {'median': statistics.median(values),
                                       'p95': values[min(len(values) - 1, int(len(values) * .95))],
                                       'min': min(values), 'max': max(values),
                                       'stdev': statistics.stdev(values) if len(values) > 1 else 0}
                result['benchmarks'][str(size)] = {'characters': size, 'samples': samples, 'summary': summary}
            passed('short and long native text: no event loss in collected samples')
        target.close()
        other.close()
        result['status'] = 'PASS'
    except BaseException as error:
        result['status'] = 'FAIL'
        result['failure_type'] = type(error).__name__
        raise
    finally:
        for p in children:
            if p.poll() is None:
                p.terminate()
                try:
                    p.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait(timeout=3)
        if display:
            x.XCloseDisplay(display)
        xvfb.terminate()
        xvfb.wait(timeout=5)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(result, indent=2) + '\n')
    passed_count = sum(test['status'] == 'PASS' for test in result['tests'])
    print(f'{passed_count} checks passed; raw GUI samples: {args.output}')


if __name__ == '__main__':
    main()
