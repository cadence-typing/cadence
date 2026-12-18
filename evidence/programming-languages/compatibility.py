"""Compare cold Rust/shell prompt bodies from two builds, without version normalization."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def prompts(binary, language, minutes):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        profile = root/'profile'
        profile.mkdir()
        (profile/'config.toml').write_text(f'[session]\nminutes={minutes}\n[keyboard]\nlayout="us"\n')
        steps = [('hello', {'scenario': 'coach-' + language}), ('resize', {'columns': 100, 'rows': 32}),
                 ('key', {'key': 'Enter', 'kind': 'press', 'modifiers': [], 'source': 'unverified'})]
        # The view digest binds the cursor and prompt; the snapshot has no version heading.
        for _ in range(10):
            steps.extend([('snapshot', {}), ('text', {'text': 'x'*20, 'inter_key_microseconds': 200000})])
        steps.append(('quit', {'flush': True}))
        script = root/'requests.jsonl'
        script.write_text(''.join(json.dumps(dict(v=1, id=str(i), op=op, args=args))+'\n'
                                  for i, (op,args) in enumerate(steps, 1)))
        env = dict(HOME=tmp, PATH='/usr/bin:/bin', XDG_CONFIG_HOME=str(root/'config'),
                   XDG_DATA_HOME=str(root/'data'), TZ='UTC')
        result = subprocess.run([binary, 'headless', '--profile-dir', profile, '--script', script],
                                env=env, cwd=root, timeout=30, check=True, capture_output=True)
        rows = [json.loads(line) for line in result.stdout.splitlines()]
        out = []
        for (op, _), row in zip(steps, rows, strict=True):
            assert row['ok'], row.get('error')
            if op == 'snapshot':
                snapshot = row['result']
                assert snapshot['screen'] == 'practice' and snapshot['view_digest']
                out.append(snapshot)
        assert len({item['view_digest'] for item in out}) == 10
        return out


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('assertions must be enabled')
    old, new = [Path(path).resolve(strict=True) for path in sys.argv[1:]]
    for name in ('rust', 'shell'):
        for duration in (5, 10, 15, 20, 30):
            before = prompts(old, name, duration)
            after = prompts(new, name, duration)
            assert before == after, (name, duration)
            print(name, duration, len(before), 'identical snapshots')
