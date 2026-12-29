//! Embedded shipped corpora + local `[sources]` directory scanner & chunker.
//!
//! Shipped banks are embedded directly via `include_str!` so the binary works
//! offline from any directory. User `[sources]` paths are scanned safely at
//! startup and chunked into clean multi-line code blocks, prose paragraphs,
//! and realistic shell commands that feed directly into daily practice.

use std::path::{Path, PathBuf};

use cap_std::fs::Dir;
use tauten::cap::ReadDir;

/// Startup-minted read-only capability for a configured local `[sources]` directory or file.
#[derive(Debug, Clone)]
pub enum SourceCap {
    Dir(ReadDir),
    File { dir: ReadDir, file_name: String },
}

const WORDS_TSV: &str = include_str!("../corpus/words-en-v2.tsv");
const PROSE_TSV: &str = include_str!("../corpus/prose-en-v2.tsv");
const CODE_RUST_TSV: &str = include_str!("../corpus/code-rust-v1.tsv");
const CODE_SHELL_TSV: &str = include_str!("../corpus/code-shell-v1.tsv");
const CODE_PYTHON_TSV: &str = include_str!("../corpus/code-python-v1.tsv");
const CODE_TS_TSV: &str = include_str!("../corpus/code-typescript-v1.tsv");

const MAX_FILES_PER_SOURCE: usize = 120;
/// Bound both individual configured files and files discovered in directories.
pub const MAX_FILE_BYTES: u64 = 64 * 1024;
const MAX_LOCAL_CHUNKS: usize = 400;

/// Built-in Lean 4, SQL, and TOML code snippets (ASCII-clean, realistic idioms).
const EXTRA_CODE_SNIPPETS: &[(&str, &str)] = &[
    (
        "lean4",
        "theorem add_comm_nat (a b : Nat) : a + b = b + a := by\n  omega",
    ),
    (
        "lean4",
        "def stepCard (c : SrsCard) (today : Nat) : SrsCard :=\n  if today < c.dueDay then c else { c with rung := c.rung + 1 }",
    ),
    (
        "lean4",
        "inductive Outcome where\n  | correct\n  | error\n  deriving Repr, DecidableEq",
    ),
    (
        "lean4",
        "structure ActivitySpec where\n  id : Nat\n  weight : Nat\n  minSec : Nat",
    ),
    (
        "lean4",
        "theorem pickBest_mem (xs : List Candidate) (b : Candidate)\n    (h : pickBest xs = some b) : b ∈ xs := by\n  cases xs with\n  | nil => simp at h",
    ),
    (
        "sql",
        "SELECT kind, skill_key, misses, attempts\nFROM skills\nWHERE attempts >= 5\nORDER BY (misses * 1000 / attempts) DESC\nLIMIT 10;",
    ),
    (
        "sql",
        "INSERT INTO srs_items (item_key, activity, rung, due_day, lapses)\nVALUES (?1, ?2, ?3, ?4, ?5)\nON CONFLICT(item_key, activity) DO UPDATE SET due_day = excluded.due_day;",
    ),
    (
        "toml",
        "[sources]\ncode = [\"~/workspace/cadence/src\"]\nprose = [\"~/notes\"]\nshell = [\"~/.config/cadence/cli.sh\"]",
    ),
    (
        "toml",
        "[profile.release]\noverflow-checks = true\nlto = \"thin\"\ncodegen-units = 1",
    ),
];

/// Curated daily developer Shell/CLI workflows (pipes, flags, redirects, jq, git, rg, docker).
const EXTRA_SHELL_SNIPPETS: &[&str] = &[
    "git log --oneline --graph --decorate -n 20",
    "rg --type rust 'unwrap\\(|expect\\(' src/ | wc -l",
    "cargo clippy --all-targets -- -D warnings && cargo test",
    "git diff --stat HEAD~3..HEAD | sort -k3 -nr",
    "gh issue list --state open --json number,title | jq -r '.[] | \"#\\(.number) \\(.title)\"'",
    "docker run --rm -v \"$PWD/lean:/work\" -w /work lean:4.35 lake build",
    "find src/ -name '*.rs' -print0 | xargs -0 wc -l | sort -n",
    "journalctl -u sshd --since '1 hour ago' -p err --no-pager",
    "tar -czf backup-2026-12-28.tar.gz ~/.local/share/cadence/v2.sqlite 2>&1",
    "curl -fsSL https://api.github.com/repos/cadence-typing/cadence | jq '.stargazers_count'",
    "sqlite3 ~/.local/share/cadence/v2.sqlite 'SELECT COUNT(*) FROM sessions;'",
    "awk -F'\\t' '$3 == \"core\" { print $2 }' corpus/words-en-v2.tsv | head -n 50",
    "ssh -o StrictHostKeyChecking=accept-new dev@10.0.0.12 'uptime && df -h /'",
    "git status --short --branch && git rev-parse --short HEAD",
    "sed -n '1,40p' ~/.config/cadence/v2.toml | grep -E '^[a-z_]+ ='",
    "hyperfine --warmup 3 './target/release/cadence --stats' 'cargo check'",
];

/// A single corpus entry ready for Law V selection.
#[derive(Debug, Clone)]
pub struct CorpusItem {
    pub id: String,
    pub text: String,
    pub source: String,
}

/// Complete loaded corpus across shipped banks and user `[sources]`.
#[derive(Debug, Clone)]
pub struct Corpus {
    pub words: Vec<String>,
    pub prose: Vec<CorpusItem>,
    pub code: Vec<CorpusItem>,
    pub shell: Vec<CorpusItem>,
    pub local_code_count: usize,
    pub local_prose_count: usize,
    pub local_shell_count: usize,
}

impl Corpus {
    /// Load shipped banks + scan startup-minted [`SourceCap`] capabilities (confined to each root).
    #[must_use]
    pub fn load_from_caps(
        code_caps: &[SourceCap],
        prose_caps: &[SourceCap],
        shell_caps: &[SourceCap],
    ) -> Self {
        let mut base = Self::embedded();
        let local_code = scan_caps_code(code_caps);
        let local_prose = scan_caps_prose(prose_caps);
        let local_shell = scan_caps_shell(shell_caps);
        base.local_code_count = local_code.len();
        base.local_prose_count = local_prose.len();
        base.local_shell_count = local_shell.len();
        base.code.extend(local_code);
        base.prose.extend(local_prose);
        base.shell.extend(local_shell);
        base
    }

    /// Load embedded shipped corpora only (zero filesystem I/O).
    #[must_use]
    pub fn embedded() -> Self {
        let words = parse_words(WORDS_TSV);
        let prose = parse_prose(PROSE_TSV);
        let mut code = Vec::new();
        code.extend(parse_code_tsv(CODE_RUST_TSV, "rust"));
        code.extend(parse_code_tsv(CODE_PYTHON_TSV, "python"));
        code.extend(parse_code_tsv(CODE_TS_TSV, "typescript"));
        for (idx, (lang, snippet)) in EXTRA_CODE_SNIPPETS.iter().enumerate() {
            if is_clean_ascii(snippet) {
                code.push(CorpusItem {
                    id: format!("builtin-{lang}-{idx}"),
                    text: (*snippet).to_string(),
                    source: (*lang).to_string(),
                });
            }
        }

        let mut shell = parse_code_tsv(CODE_SHELL_TSV, "shell");
        for (idx, cmd) in EXTRA_SHELL_SNIPPETS.iter().enumerate() {
            shell.push(CorpusItem {
                id: format!("builtin-cli-{idx}"),
                text: (*cmd).to_string(),
                source: "cli".to_string(),
            });
        }

        Self {
            words,
            prose,
            code,
            shell,
            local_code_count: 0,
            local_prose_count: 0,
            local_shell_count: 0,
        }
    }
}

fn parse_words(raw: &str) -> Vec<String> {
    raw.lines()
        .filter_map(|line| {
            let mut cols = line.split('\t');
            let _rank = cols.next()?;
            let word = cols.next()?.trim();
            if word.len() >= 2 && word.is_ascii() {
                Some(word.to_string())
            } else {
                None
            }
        })
        .take(6_000)
        .collect()
}

fn parse_prose(raw: &str) -> Vec<CorpusItem> {
    raw.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let (src, body) = line.split_once('\t')?;
            let text = body.trim();
            if text.len() >= 40 && text.len() <= 260 && is_clean_ascii(text) {
                Some(CorpusItem {
                    id: format!("prose-{i}"),
                    text: text.to_string(),
                    source: src.to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

fn parse_code_tsv(raw: &str, lang: &str) -> Vec<CorpusItem> {
    raw.lines()
        .filter_map(|line| {
            let (id, escaped) = line.split_once('\t')?;
            let text = unescape_tsv_newlines(escaped.trim());
            if text.len() >= 12 && text.len() <= 240 && is_clean_ascii(&text) {
                Some(CorpusItem {
                    id: id.to_string(),
                    text,
                    source: lang.to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

fn unescape_tsv_newlines(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push_str("    "),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn is_clean_ascii(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c == '\n' || (c.is_ascii() && !c.is_ascii_control()))
}

fn looks_like_secret(s: &str) -> bool {
    let upper = s.to_ascii_uppercase();
    upper.contains("BEGIN PRIVATE KEY")
        || upper.contains("API_KEY=")
        || upper.contains("SECRET_KEY=")
        || upper.contains("PASSWORD=")
        || upper.contains("TOKEN=GHP_")
}

fn matches_ext(path: &Path, allowed_exts: &[&str]) -> bool {
    if allowed_exts.is_empty() {
        return true;
    }
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| allowed_exts.iter().any(|a| a.eq_ignore_ascii_case(ext)))
}

fn read_cap_files(caps: &[SourceCap], allowed_exts: &[&str]) -> Vec<(String, String)> {
    let mut loaded = Vec::new();
    for cap in caps {
        if loaded.len() >= MAX_FILES_PER_SOURCE {
            break;
        }
        let (dir, paths) = match cap {
            SourceCap::File { dir, file_name }
                if matches_ext(Path::new(file_name), allowed_exts) =>
            {
                (dir, vec![PathBuf::from(file_name)])
            }
            SourceCap::File { .. } => continue,
            SourceCap::Dir(dir) => (dir, discover_files(dir, allowed_exts)),
        };
        for rel in paths {
            if loaded.len() >= MAX_FILES_PER_SOURCE {
                break;
            }
            if let Ok(content) = dir.read_to_string(&rel)
                && (content.len() as u64) <= MAX_FILE_BYTES
            {
                let label = rel.file_name().and_then(|n| n.to_str()).unwrap_or("local");
                loaded.push((label.to_string(), content));
            }
        }
    }
    loaded
}

// Tauten's ReadDir can read a relative file, but cannot enumerate one.
// Bind traversal to the same root at startup; never walk an ambient path.
#[tauten::startup]
fn discover_files(root: &ReadDir, allowed_exts: &[&str]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(dir) = Dir::open_ambient_dir(root.root(), cap_std::ambient_authority()) {
        walk_confined_dir(&dir, Path::new("."), allowed_exts, &mut files, 0);
        files.sort();
    }
    files
}

fn walk_confined_dir(
    root: &Dir,
    rel: &Path,
    allowed_exts: &[&str],
    out: &mut Vec<PathBuf>,
    depth: usize,
) {
    if depth > 6 || out.len() >= MAX_FILES_PER_SOURCE {
        return;
    }
    let Ok(meta) = root.symlink_metadata(rel) else {
        return;
    };
    if meta.is_file() {
        if meta.len() <= MAX_FILE_BYTES && matches_ext(rel, allowed_exts) {
            out.push(rel.to_path_buf());
        }
        return;
    }
    if meta.is_dir() {
        if depth > 0
            && let Some(name) = rel.file_name().and_then(|n| n.to_str())
            && matches!(
                name,
                ".git" | "target" | "node_modules" | ".lake" | "dist" | "__pycache__"
            )
        {
            return;
        }
        let Ok(entries) = root.read_dir(rel) else {
            return;
        };
        for entry in entries.flatten() {
            let child_rel = rel.join(entry.file_name());
            walk_confined_dir(root, &child_rel, allowed_exts, out, depth.saturating_add(1));
            if out.len() >= MAX_FILES_PER_SOURCE {
                break;
            }
        }
    }
}

fn scan_caps_code(caps: &[SourceCap]) -> Vec<CorpusItem> {
    let files = read_cap_files(
        caps,
        &[
            "rs", "py", "ts", "tsx", "js", "lean", "sql", "toml", "go", "c", "h",
        ],
    );
    chunk_code_contents(&files)
}

fn scan_caps_prose(caps: &[SourceCap]) -> Vec<CorpusItem> {
    let files = read_cap_files(caps, &["md", "txt", "org"]);
    chunk_prose_contents(&files)
}

fn scan_caps_shell(caps: &[SourceCap]) -> Vec<CorpusItem> {
    let files = read_cap_files(caps, &["sh", "bash", "zsh", "txt"]);
    chunk_shell_contents(&files)
}

fn chunk_code_contents(files: &[(String, String)]) -> Vec<CorpusItem> {
    let mut chunks = Vec::new();
    for (label, content) in files {
        let lines: Vec<&str> = content.lines().collect();
        let mut i = 0;
        while i < lines.len() && chunks.len() < MAX_LOCAL_CHUNKS {
            let mut block = Vec::new();
            let mut chars = 0usize;
            while i < lines.len() && block.len() < 4 && chars < 160 {
                let raw = lines.get(i).copied().unwrap_or_default().trim_end();
                i = i.saturating_add(1);
                if raw.trim().is_empty() {
                    if !block.is_empty() {
                        break;
                    }
                    continue;
                }
                if raw.len() > 88 || !is_clean_ascii(raw) || looks_like_secret(raw) {
                    block.clear();
                    break;
                }
                chars = chars.saturating_add(raw.len());
                block.push(raw);
            }
            if !block.is_empty() {
                let dedented = dedent_lines(&block);
                if dedented.len() >= 30 && dedented.len() <= 220 {
                    let id = format!("local-code-{}", chunks.len());
                    chunks.push(CorpusItem {
                        id,
                        text: dedented,
                        source: format!("local:{label}"),
                    });
                }
            }
        }
    }
    chunks
}

fn chunk_prose_contents(files: &[(String, String)]) -> Vec<CorpusItem> {
    let mut chunks = Vec::new();
    for (label, content) in files {
        for para in content.split("\n\n") {
            if chunks.len() >= MAX_LOCAL_CHUNKS {
                break;
            }
            let cleaned: String = para
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("```"))
                .collect::<Vec<_>>()
                .join(" ");
            if cleaned.len() >= 45
                && cleaned.len() <= 240
                && is_clean_ascii(&cleaned)
                && !looks_like_secret(&cleaned)
            {
                let id = format!("local-prose-{}", chunks.len());
                chunks.push(CorpusItem {
                    id,
                    text: cleaned,
                    source: format!("local:{label}"),
                });
            }
        }
    }
    chunks
}

fn chunk_shell_contents(files: &[(String, String)]) -> Vec<CorpusItem> {
    let mut chunks = Vec::new();
    for (label, content) in files {
        for line in content.lines() {
            if chunks.len() >= MAX_LOCAL_CHUNKS {
                break;
            }
            let trimmed = line.trim();
            if trimmed.len() >= 14
                && trimmed.len() <= 140
                && !trimmed.starts_with('#')
                && is_clean_ascii(trimmed)
                && !looks_like_secret(trimmed)
            {
                let id = format!("local-shell-{}", chunks.len());
                chunks.push(CorpusItem {
                    id,
                    text: trimmed.to_string(),
                    source: format!("local:{label}"),
                });
            }
        }
    }
    chunks
}

fn dedent_lines(lines: &[&str]) -> String {
    let min_indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.bytes().take_while(|&b| b == b' ').count())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|l| l.get(min_indent..).unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[cfg(unix)]
    #[test]
    fn discovery_does_not_descend_through_links_or_build_directories() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("project");
        fs::create_dir_all(root.join("target")).unwrap();
        fs::write(root.join("target/generated.rs"), "ignored").unwrap();
        fs::write(tmp.path().join("outside.rs"), "ignored").unwrap();
        std::os::unix::fs::symlink(tmp.path(), root.join("link")).unwrap();
        fs::write(root.join("source.rs"), "selected").unwrap();
        let caps = [SourceCap::Dir(ReadDir::open(root).unwrap())];
        let files = read_cap_files(&caps, &["rs"]);
        assert_eq!(files, [("source.rs".into(), "selected".into())]);
    }

    #[test]
    fn corpus_loads_embedded_and_local_sources() {
        let dir = TempDir::new().unwrap();
        let code_file = dir.path().join("sample.rs");
        fs::write(
            &code_file,
            "fn demo(x: u32) -> u32 {\n    let y = x + 1;\n    y * 2\n}\n",
        )
        .unwrap();
        let note_file = dir.path().join("note.md");
        fs::write(
            &note_file,
            "# Heading\n\nTyping practice works best when every real activity feeds one unified skill model.\n",
        )
        .unwrap();
        let sh_file = dir.path().join("cmds.sh");
        fs::write(
            &sh_file,
            "# comment\nrg --type rust 'TODO' src/ | head -n 20\n",
        )
        .unwrap();

        let caps = [SourceCap::Dir(ReadDir::open(dir.path()).unwrap())];
        let corpus = Corpus::load_from_caps(&caps, &caps, &caps);
        assert!(corpus.words.len() > 1000);
        assert!(corpus.prose.len() > 50);
        assert!(corpus.code.len() > 50);
        assert!(corpus.shell.len() > 20);
        assert_eq!(corpus.local_code_count, 1);
        assert_eq!(corpus.local_prose_count, 1);
        assert_eq!(corpus.local_shell_count, 1);
    }
}
