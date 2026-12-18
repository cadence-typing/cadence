"""Offline controls for the authored code bank gate. No snippets are run."""
import json
from pathlib import Path
import shutil
import tempfile
import unittest

from corpus import check_code as code


class CodeBanks(unittest.TestCase):
    def test_decode_once_before_counting_adjacent_units(self):
        raw = r'''printf '%s\\n' "${name}"\n[ -n "$name" ] && echo ':::' '''.rstrip()
        text = code.payload(raw, 'example')
        self.assertIn("'%s\\n'", text)
        self.assertIn('\n[', text)
        self.assertEqual(code.occurrences(text, '::'), 2)
        self.assertEqual(code.occurrences(text, '${'), 1)
        self.assertEqual(code.occurrences('-> => ->', '->'), 2)
        self.assertEqual(code.occurrences('-> => ->', '=>'), 1)
        self.assertEqual(code.occurrences('-> => ->', '>-'), 0)
        self.assertEqual(code.band('abcde!!!!'), (0, 0))
        self.assertEqual(code.band('abcde!!!!!'), (1, 1))

    def test_invalid_content_id_role_and_escapes(self):
        raw = 'let clean = total >= limit;'
        sid = code.identity('rust', raw)
        line = f'{sid}\tpractice\tguard\tdemo\t{raw}'
        for bad in [line.replace(sid, 'rust-1'), line.replace('total', 'other'),
                    line.replace('practice', 'baseline'), line.replace('demo', ''),
                    line + '\\', line + r'\t', line + 'é', line + '\x00', line + '\t']:
            with self.subTest(bad=bad), self.assertRaises(code.Bad):
                list(code.rows('rust', 'practice', [bad]))

    def test_text_family_and_renamed_template_cannot_cross_roles(self):
        def snippet(role, family, text):
            return code.identity('rust', text), role, 'guard', family, text

        a = 'let active = count != 300;'
        b = 'let changed = size != 123;'
        c = 'if value <= 10 { return; }'
        practice = snippet('practice', 'flag', a)
        for rows, cause in [
            ([practice, practice], 'duplicate ID'),
            ([practice, snippet('baseline', 'flag', c)], 'cross-role family'),
            ([practice, snippet('follow-up', 'other', b)], 'cross-role template'),
            ([snippet('baseline', 'a', a), snippet('follow-up', 'b', b)], 'cross-role template'),
        ]:
            with self.subTest(cause=cause), self.assertRaisesRegex(code.Bad, cause):
                code.coverage('rust', [], rows)
        with self.assertRaisesRegex(code.Bad, 'cross-role template'):
            code.coverage('rust', [a], [snippet('baseline', 'check', b)])
        self.assertEqual(code.shape('rust', 'let a = "rust";'),
                         code.shape('rust', 'let b = "shell";'))

    def test_reordering_preserves_identity_and_mismatched_bands_do_not_count(self):
        def bank(kind):
            lines = code.lines_of(code.CORPUS / f'coach-rust-{kind}-v1.tsv')
            return list(code.rows('rust', kind, lines))

        rows = bank('practice') + bank('reserved')
        report = code.coverage('rust', [], rows)
        self.assertEqual(report, code.coverage('rust', [], reversed(rows)))
        self.assertIn('rust\t::\tpractice\tguard\t1\t1\t0\tunavailable', report)
        self.assertIn('rust\t=>\tbaseline\tmapping\t20\t40\t20\tavailable', report)
        # One substituted check has the right pair but a different length band.
        index = next(i for i, row in enumerate(rows) if row[1] == 'follow-up' and '->' in row[-1])
        _, role, context, family, text = rows[index]
        text = text.replace('fn ', 'fn alternative_', 1)
        rows[index] = code.identity('rust', text), role, context, family, text
        with self.assertRaisesRegex(code.Bad, 'insufficient matched reserved IDs'):
            code.coverage('rust', [], rows)
        with self.assertRaisesRegex(code.Bad, 'insufficient practice families'):
            code.coverage('rust', [], bank('reserved'))

    def test_four_language_coverage_and_preserved_layout(self):
        for language, indent, target in [('python', 4, '**'), ('typescript', 2, '?.')]:
            with self.subTest(language=language):
                plain = code.check(language, code.CORPUS / f'code-{language}-v1.tsv')
                self.assertTrue(any('\n' + ' ' * indent in text for text in plain))
                self.assertTrue(any('"' in text for text in plain))
                samples = [row for kind in code.ROLES for row in code.rows(
                    language, kind, code.lines_of(code.CORPUS / f'coach-{language}-{kind}-v1.tsv'))]
                report = code.coverage(language, plain, samples)
                self.assertEqual(report, code.coverage(language, plain, reversed(samples)))
                self.assertTrue(any(line.startswith(f'{language}\t{target}\tbaseline\t')
                                    and line.endswith('\t20\tavailable') for line in report))
                # A single missing matched identity must fail even with repeated hits.
                removed = next(row for row in samples if row[1] == 'follow-up' and target in row[-1])
                samples.remove(removed)
                with self.assertRaisesRegex(code.Bad, 'insufficient matched reserved IDs'):
                    code.coverage(language, plain, samples)

    def test_actual_corpus_and_corrupt_manifest_or_report(self):
        self.assertGreater(code.verify(), 0)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for pattern in ('coach-*.tsv', 'code-*.tsv', 'manifest.json'):
                for path in code.CORPUS.glob(pattern):
                    shutil.copyfile(path, root / path.name)
            report = root / code.REPORT
            report.write_text('stale\n')
            with self.assertRaisesRegex(code.Bad, 'stale report'):
                code.verify(root)
            path = root / 'manifest.json'
            manifest = json.loads(path.read_bytes())
            manifest['coaching']['banks']['coach-shell-reserved-v1.tsv']['snippets'] += 1
            path.write_text(json.dumps(manifest))
            with self.assertRaisesRegex(code.Bad, 'manifest'):
                code.verify(root)
