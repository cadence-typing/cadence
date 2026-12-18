#!/usr/bin/env python3
"""Validate plain and coaching banks without executing any snippet (#114)."""
from collections import Counter, defaultdict
from hashlib import sha256
import json
import os
from pathlib import Path
from string import punctuation
import re
import sys

MIN_SNIPPETS = 150
MIN_CHARS, MAX_CHARS = 20, 300
MAX_LINES, MAX_LINE_LEN = 8, 72

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))


class Bad(Exception):
    pass


def decode(raw, where):
    out = []
    i = 0
    while i < len(raw):
        c = raw[i]
        if c == "\\":
            nxt = raw[i + 1] if i + 1 < len(raw) else ""
            if nxt == "n":
                out.append("\n")
            elif nxt == "\\":
                out.append("\\")
            else:
                raise Bad(f"{where}: backslash must be followed by 'n' or '\\' (col {i + 1})")
            i += 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


def lines_of(path):
    try:
        with open(path, "rb") as fh:
            data = fh.read()
    except OSError as e:
        raise Bad(f"{path}: cannot read: {e}")
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as e:
        raise Bad(f"{path}: not valid UTF-8: {e}")
    if b"\r" in data:
        raise Bad(f"{path}: contains CR; LF line ends required")
    if not text.endswith("\n"):
        raise Bad(f"{path}: file must end with a newline")
    return text[:-1].split("\n")


def payload(raw, where):
    body = decode(raw, where)
    for ch in body:
        if ch != "\n" and not (0x20 <= ord(ch) <= 0x7E):
            raise Bad(f"{where}: disallowed character {ch!r}")
    if not MIN_CHARS <= len(body) <= MAX_CHARS:
        raise Bad(f"{where}: length {len(body)} not in {MIN_CHARS}..{MAX_CHARS}")
    parts = body.split("\n")
    if len(parts) > MAX_LINES:
        raise Bad(f"{where}: {len(parts)} lines, max {MAX_LINES}")
    if not parts[0].strip() or not parts[-1].strip():
        raise Bad(f"{where}: blank first or last line")
    for k, part in enumerate(parts, 1):
        if part != part.rstrip(" "):
            raise Bad(f"{where}: trailing space on snippet line {k}")
        if len(part) > MAX_LINE_LEN:
            raise Bad(f"{where}: snippet line {k} has {len(part)} chars, max {MAX_LINE_LEN}")
    return body


def check(prefix, path):
    lines = lines_of(path)
    idre = re.compile(rf"^{prefix}-(\d{{3,}})$")
    seen = set()
    for n, line in enumerate(lines, 1):
        where = f"{path}:{n}"
        if line.count("\t") != 1:
            raise Bad(f"{where}: expected exactly one tab, found {line.count(chr(9))}")
        sid, raw = line.split("\t")
        m = idre.match(sid)
        if not m or len(m.group(1)) != 3 or sid != f"{prefix}-{n:03d}":
            raise Bad(f"{where}: id {sid!r} should be {prefix}-{n:03d}")
        body = payload(raw, f"{where}: ({sid})")
        if body in seen:
            raise Bad(f"{where}: ({sid}) duplicate snippet text")
        seen.add(body)
    if len(lines) < MIN_SNIPPETS:
        raise Bad(f"{path}: only {len(lines)} snippets, need at least {MIN_SNIPPETS}")
    return seen


# RFC 2026-12-16-adaptive-code-practice, first bank encoding. These
# minima describe authored capacity, not evidence of learner improvement.
TARGETS = {
    "rust": ("::", "->", "=>", "||", "!=", ">=", "<="),
    "shell": ("&&", "||", ">>", "$(", "${"),
    "python": ("==", "!=", ">=", "<=", "**"),
    "typescript": ("=>", "?.", "??", "&&", "||"),
}
LENGTH_BAND, SYMBOL_BAND = 10, 5
MIN_FAMILIES, CHECK_IDS = 3, 20
ROLES = {"practice": ("practice",), "reserved": ("baseline", "follow-up")}
NAME = re.compile(r"[a-z]+(?:-[a-z]+)*")
CORPUS = Path(ROOT) / "corpus"
REPORT = "coach-coverage-v1.tsv"


def identity(language, text):
    return f"{language}-{sha256(text.encode('ascii')).hexdigest()}"


def shape(language, text):
    # Conservative collision detector, not a parser. Authored family names
    # additionally catch rewrites beyond identifier and literal changes.
    def literal(match):
        token = match.group()
        if language == 'shell' and token.startswith('"') and '$' in token:
            return token  # Expansions in double quotes are expressions.
        return '""'

    text = re.sub(r""""(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'""", literal, text)
    return tuple(re.findall(r'\w+|[^\s\w]', re.sub(r'\w+', 'x', text)))


def occurrences(text, pair):
    return sum(text.startswith(pair, i) for i in range(len(text)))


def band(text):
    return len(text) // LENGTH_BAND, sum(ch in punctuation for ch in text) // SYMBOL_BAND


def rows(language, kind, lines):
    for n, line in enumerate(lines, 1):
        where = f"{language} {kind}:{n}"
        fields = line.split("\t")
        if len(fields) != 5:
            raise Bad(f"{where}: expected id, role, context, family, snippet")
        sid, role, context, family, raw = fields
        if role not in ROLES[kind] or not NAME.fullmatch(context) or not NAME.fullmatch(family):
            raise Bad(f"{where}: invalid role, context or family")
        body = payload(raw, where)
        if sid != identity(language, body):
            raise Bad(f"{where}: invalid content ID")
        yield sid, role, context, family, body


def coverage(language, plain, snippets):
    seen = {identity(language, text) for text in plain}
    owners = {shape(language, text): "practice" for text in plain}
    families = {}
    practice = defaultdict(set)
    counts = defaultdict(Counter)
    opportunities = Counter()
    for sid, role, context, family, text in snippets:
        if sid in seen:
            raise Bad(f"{sid}: duplicate ID or plain pack text")
        seen.add(sid)
        if families.setdefault(family, role) != role:
            raise Bad(f"{sid}: cross-role family {family}")
        pattern = shape(language, text)
        if owners.setdefault(pattern, role) != role:
            raise Bad(f"{sid}: cross-role template ({role} vs {owners[pattern]}) {family}")
        for pair in TARGETS[language]:
            hits = occurrences(text, pair)
            if hits:
                key = pair, role, context
                counts[key][band(text)] += 1
                opportunities[key] += hits
                if role == "practice":
                    practice[pair].add((family, pattern))
    lines = []
    for pair in TARGETS[language]:
        if min(len({k[i] for k in practice[pair]}) for i in (0, 1)) < MIN_FAMILIES:
            raise Bad(f"{language} {pair}: insufficient practice families")
        available = False
        for ctx in sorted({ctx for target, _, ctx in counts if target == pair}):
            matched = (counts[pair, 'baseline', ctx] & counts[pair, 'follow-up', ctx]).total()
            available |= matched >= CHECK_IDS
            for role in ('practice', 'baseline', 'follow-up'):
                key = pair, role, ctx
                fields = [language, pair, role, ctx, counts[key].total(), opportunities[key],
                          matched, 'available' if matched >= CHECK_IDS else 'unavailable']
                lines.append('\t'.join(map(str, fields)))
        if not available:
            raise Bad(f"{language} {pair}: insufficient matched reserved IDs in any one context")
    return lines


def inventory(root=CORPUS):
    report = ['language\tpair\trole\tcontext\tids\topportunities\tmatched_per_side\tcheck_capacity']
    banks = {}
    for language in TARGETS:
        plain = check(language, root / f'code-{language}-v1.tsv')
        snippets = []
        for kind in ROLES:
            path = root / f'coach-{language}-{kind}-v1.tsv'
            parsed = list(rows(language, kind, lines_of(path)))
            snippets.extend(parsed)
            banks[path.name] = {'sha256': sha256(path.read_bytes()).hexdigest(),
                                'snippets': len(parsed)}
        report.extend(coverage(language, plain, snippets))
    return {'version': 1, 'source': 'written for this repository',
            'licence': 'Apache-2.0 OR MIT', 'report': REPORT, 'banks': banks}, '\n'.join(report) + '\n'


def verify(root=CORPUS):
    expected, report = inventory(root)
    manifest = json.loads((root / 'manifest.json').read_bytes())
    if manifest.get('coaching') != expected:
        raise Bad('coaching manifest: wrong bank count, digest, version, source or licence')
    if (root / REPORT).read_bytes() != report.encode('ascii'):
        raise Bad(f'{REPORT}: stale report')
    return sum(bank['snippets'] for bank in expected['banks'].values())


def main():
    try:
        print(f'OK: plain packs and {verify()} coaching snippets; {REPORT}')
    except (Bad, OSError, ValueError) as e:
        print(f'FAIL {e}', file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
