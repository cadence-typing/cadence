"""Run a real words exercise across the schema 7 -> 8 boundary in an isolated HOME."""
from pathlib import Path
import json, os, pty, select, signal, subprocess, sys, tempfile, termios, time
old, new = [str(Path(path).resolve()) for path in sys.argv[1:]]
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    cfg = root/'config/cadence/config.toml'
    cfg.parent.mkdir(parents=True)
    cfg.write_text('[keyboard]\nlayout = "us"\n')
    env = dict(HOME=tmp, XDG_CONFIG_HOME=str(root/'config'), XDG_DATA_HOME=str(root/'data'), PATH='/usr/bin:/bin', TERM='xterm-256color')
    def play(binary):
        pid, fd = pty.fork()
        if pid == 0:
            termios.tcsetwinsize(0, (32, 100))
            os.execve(binary, [binary, '--minutes', '5', '--track', 'words', '--utc-offset', '+00:00'], env)
        def wait(needle):
            buf = b''
            end = time.monotonic() + 20
            while needle not in buf:
                if not select.select([fd], [], [], max(0, end-time.monotonic()))[0]:
                    raise RuntimeError((needle,buf[-400:]))
                block = os.read(fd, 65536)
                if not block: raise EOFError()
                buf = (buf + block)[-131072:]
        try:
            wait(b"Today's practice")
            os.write(fd, b'\r')
            wait(b'native scaling unavailable')
            os.write(fd, b'work\x7fking today\x03')
            wait(b'Session review')
            os.write(fd, b'\r')
            wait(b'\x1b[?1049l')
        except BaseException:
            os.kill(pid, signal.SIGTERM)
            os.waitpid(pid, 0)
            raise
        finally:
            if sys.exc_info()[0]: os.close(fd)
        status = os.waitpid(pid, 0)[1]
        os.close(fd)
        assert status == 0, status
    def cli(binary, *args):
        subprocess.run([binary,*args], cwd=tmp, env=env, check=True, stdout=subprocess.PIPE, timeout=20)
    def export(binary, name):
        path = root/name
        cli(binary, 'export', '--output', path)
        return json.loads(path.read_bytes())
    play(old)
    before = export(old,'before')
    backup = root/'before.sqlite3'
    cli(old, 'backup', '--output', backup)
    assert before['schema_version']==7 and before['sessions'][0]['chunks'][0]['payload']['encoding']==1
    after = export(new,'after')
    assert after['schema_version']==8 and before['sessions']==after['sessions']
    print('schema 7 -> 8: unchanged full live session including chunk bytes, digest and chain')
    play(new)
    mixed = export(new,'mixed')
    sessions = mixed['sessions']
    assert len(sessions)==2 and sessions[:1]==before['sessions'] and sessions[1]['provenance']=='live'
    chunk = sessions[1]['chunks'][0]['payload']
    assert chunk['encoding']==2 and chunk['word_pairs']['observations']
    print('live mixed export:',len(chunk['word_pairs']['observations']),'new word-pair rows')
    refusal = subprocess.run([old,'export','--output',root/'bad'],cwd=tmp,env=env,capture_output=True,timeout=20)
    assert refusal.returncode and b'newer' in refusal.stderr and not (root/'bad').exists(),refusal.stderr
    assert export(new,'after-refusal')['sessions']==sessions
    print('rc.3 refused schema 8 without damage')
    cli(old,'restore','--from',backup)
    restored=export(old,'restored')
    assert restored['schema_version']==7 and restored['sessions']==before['sessions']
    print('rc.3 restore from pre-upgrade backup preserved original records')
