"""Real words and code PTYs across schema 8 -> 9, in an isolated HOME."""
from pathlib import Path
import json, os, pty, select, signal, subprocess, sys, tempfile, termios, time
old, new = [str(Path(path).resolve()) for path in sys.argv[1:]]
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    cfg = root/'config/cadence/config.toml'
    cfg.parent.mkdir(parents=True)
    cfg.write_text('[keyboard]\nlayout = "us"\n')
    env = dict(HOME=tmp, XDG_CONFIG_HOME=str(root/'config'), XDG_DATA_HOME=str(root/'data'), PATH='/usr/bin:/bin', TERM='xterm-256color')
    def play(binary, language=None):
        args = ['--pack', 'code-' + language, '--coach'] if language else ['--track', 'words']
        pid, fd = pty.fork()
        if pid == 0:
            termios.tcsetwinsize(0, (32, 100))
            os.execve(binary, [binary, '--minutes', '5', *args, '--utc-offset', '+00:00'], env)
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
            wait(b'Code practice' if language else b'Session review')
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
    assert before['schema_version']==8 and before['sessions'][0]['chunks'][0]['payload']['encoding']==2
    after = export(new,'after')
    assert after['schema_version']==9 and before['sessions']==after['sessions']
    assert not after['code_checks']['restored'] and not after['code_checks']['retirements']
    print('schema 8 -> 9: unchanged full live session including words, digest and chain')
    for language in ('rust','shell'):
        play(new,language)
    mixed = export(new,'mixed')
    sessions = mixed['sessions']
    assert len(sessions)==3 and sessions[:1]==before['sessions']
    for session,lang in zip(sessions[1:],('rust','shell'),strict=True):
        assert session['provenance']=='live'
        chunk = session['chunks'][0]['payload']
        assert chunk['encoding']==3 and chunk['code_pairs']['item'].startswith(lang+'-')
        print(lang, 'live mixed export:',len(chunk['code_pairs']['observations']),'code transitions')
    updated = root/'schema9.sqlite3'
    cli(new,'backup','--output',updated)
    cli(new,'restore','--from',updated)
    check = export(new,'restored9')
    assert check['sessions']==sessions and check['code_checks']['restored']
    print('schema 9 restore: all records retained, fresh checks disabled')
    refusal = subprocess.run([old,'export','--output',root/'bad'],cwd=tmp,env=env,capture_output=True,timeout=20)
    assert refusal.returncode and b'newer' in refusal.stderr and not (root/'bad').exists(),refusal.stderr
    assert export(new,'after-refusal')['sessions']==sessions
    print('rc.4 refused schema 9 without damage')
    # A restore retains the replaced DB. A second restore must not overwrite it.
    previous = root/'data/cadence/progress.sqlite3.previous'
    blocked = subprocess.run([old,'restore','--from',backup],cwd=tmp,env=env,capture_output=True,timeout=20)
    assert blocked.returncode and b'refusing to overwrite' in blocked.stderr and previous.is_file()
    assert export(new,'after-blocked-restore')['sessions']==sessions
    previous.rename(root/'saved-previous.sqlite3')
    print('prior .previous preserved; repeated restore refused until archived')
    cli(old,'restore','--from',backup)
    restored=export(old,'restored')
    assert restored['schema_version']==8 and restored['sessions']==before['sessions']
    print('rc.4 restore from pre-upgrade backup preserved original records')
