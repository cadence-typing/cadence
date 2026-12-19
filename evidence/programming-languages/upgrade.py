"""Schema 9 → 10 black-box PTYs. Usage: python3 upgrade.py RC5 CANDIDATE."""
import hashlib
import json
import os
from pathlib import Path
import pty
import select
import signal
import subprocess
import sys
import tempfile
import termios
import time


def practice(binary, env, language):
    """Reach a real snippet and interrupt, without executing or logging it."""
    pid, master = pty.fork()
    if not pid:
        termios.tcsetwinsize(0, (18, 60))
        os.execve(binary, [binary, '--pack', 'code-' + language, '--coach',
                           '--minutes', '5', '--utc-offset', '+00:00'], env)
    try:
        buf = b''
        for marker, keys in [(b"Today's practice", b'\r'),
                             (b'native scaling unavailable', b'work\x7fking today\x03'),
                             (b'Code practice', b'\r'), (b'\x1b[?1049l', b'')]:
            deadline = time.monotonic() + 20
            while marker not in buf:
                left = deadline - time.monotonic()
                if left <= 0 or not select.select([master], [], [], left)[0]:
                    raise TimeoutError((language, marker))
                block = os.read(master, 65536)
                if not block:
                    raise EOFError((language, marker))
                buf = (buf + block)[-131072:]
            buf = buf.partition(marker)[2]
            if keys and os.write(master, keys) != len(keys):
                raise IOError('short PTY input')
    except BaseException:
        os.kill(pid, signal.SIGKILL)
        raise
    finally:
        # Closing the master first can SIGHUP the child after the last frame.
        status = os.waitpid(pid, 0)[1]
        os.close(master)
    if status:
        raise RuntimeError((language, status))


def check(root, old, new):
    cfg = root / 'config/cadence/config.toml'
    cfg.parent.mkdir(parents=True)
    cfg.write_text('[keyboard]\nlayout="us"\n[display]\nhigh_contrast=true\n')
    env = dict(HOME=str(root), XDG_CONFIG_HOME=str(root/'config'), XDG_DATA_HOME=str(root/'data'),
               PATH='/usr/bin:/bin', TERM='xterm-256color')

    def run(binary, *args, refusal=None):
        p = subprocess.run([binary, *args], env=env, cwd=root, timeout=20, capture_output=True)
        if refusal is None:
            p.check_returncode()
        elif not p.returncode or refusal not in p.stderr:
            raise RuntimeError(('expected refusal', refusal, p.returncode))

    def export(binary, name, schema):
        path = root/name
        run(binary, 'export', '--output', path)
        doc = json.loads(path.read_bytes())
        assert doc['schema_version'] == schema, (name, doc['schema_version'])
        return doc['sessions'], doc['code_checks']

    for lang in ('rust', 'shell'):
        practice(old, env, lang)
    original = export(old, 'original.json', 9)
    backup = root/'before.sqlite3'
    run(old, 'backup', '--output', backup)
    assert len(original[0]) == 2 and not original[1]['restored']
    print('schema 9: live Rust and shell sessions backed up', flush=True)
    assert export(new, 'migrated.json', 10) == original
    print('schema 10: unchanged sessions, digests, chains and ledger')
    for lang in ('python', 'typescript'):
        practice(new, env, lang)
    sessions, ledger = export(new, 'combined.json', 10)
    assert sessions[:2] == original[0] and not ledger['restored']
    for session, lang in zip(sessions, ('rust', 'shell', 'python', 'typescript'), strict=True):
        payload = session['chunks'][0]['payload']
        assert session['provenance'] == 'live' and payload['encoding'] == 3
        pairs = payload['code_pairs']
        assert pairs['item'].startswith(lang + '-') and pairs['observations']
        print(lang, 'live mixed transitions:', len(pairs['observations']))
    run(old, 'export', '--output', root/'bad', refusal=b'newer')
    assert not (root/'bad').exists() and export(new, 'unchanged.json', 10) == (sessions, ledger)
    print('schema 9 reader refused schema 10 without modifying history')
    run(new, 'restore', '--from', backup)
    restored, checks = export(new, 'restored10.json', 10)
    assert restored == original[0] and checks['restored']
    print('schema 9 backup restored under schema 10: no fresh checks')
    previous = root/'data/cadence/progress.sqlite3.previous'
    digest = hashlib.sha256(previous.read_bytes()).digest()
    run(old, 'restore', '--from', backup, refusal=b'refusing to overwrite')
    assert hashlib.sha256(previous.read_bytes()).digest() == digest
    assert export(new, 'refused.json', 10) == (restored, checks)
    previous.rename(root/'archived-previous.sqlite3')
    run(old, 'restore', '--from', backup)
    old_sessions, old_checks = export(old, 'rolled-back.json', 9)
    assert old_sessions == original[0] and old_checks['restored']
    assert export(new, 'reopened.json', 10) == (old_sessions, old_checks)
    print('previous file protected; rollback and re-upgrade retained the restore restriction')


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('assertions must be enabled')
    old_path, new_path = [str(Path(arg).resolve(strict=True)) for arg in sys.argv[1:]]
    with tempfile.TemporaryDirectory() as work:
        check(Path(work), old_path, new_path)
