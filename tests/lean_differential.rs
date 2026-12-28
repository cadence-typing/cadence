#![cfg(test)]
//! Differential tests comparing Rust runtime (`src/calculus.rs`, `src/ledger.rs`)
//! directly against the compiled Lean 4 Calculus executable `lean/.lake/build/bin/cadence-calc`.

use std::path::PathBuf;
use std::process::Command;

use cadence::calculus::{
    ActivitySpec, Candidate, PaceConfig, SrsCard, SrsOutcome, apportion, decay_weight,
    error_posterior_bps, exploration_bonus, priority_score, select_block, step_card, step_pace,
};
use cadence::ledger::{
    CorrectionMode, Ledger, LedgerEvent, TargetToken, TokenKind, accuracy_bps, net_wpm_x10,
};
use proptest::prelude::*;

fn lean_oracle_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lean/.lake/build/bin/cadence-calc")
}

fn run_oracle(args: &[String]) -> String {
    let bin = lean_oracle_path();
    assert!(
        bin.exists(),
        "Lean oracle {} not built; run ./scripts/verify-lean.sh first",
        bin.display()
    );
    let out = Command::new(&bin)
        .args(args)
        .output()
        .expect("spawn cadence-calc");
    assert!(
        out.status.success(),
        "cadence-calc failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("utf8 stdout")
        .trim()
        .to_string()
}

#[test]
fn diff_skill_posterior_matches_lean() {
    let cases = [
        (0u64, 0u64, 0u64, 0u64),
        (5, 1, 200, 7),
        (12, 3, 150, 14),
        (100, 10, 50, 21),
        (3, 9, 400, 3), // misses > attempts clamped cleanly
    ];
    for (a, m, lat, age) in cases {
        let got = run_oracle(&[
            "skill".into(),
            a.to_string(),
            m.to_string(),
            lat.to_string(),
            age.to_string(),
        ]);
        let err = error_posterior_bps(a, m);
        let exp = exploration_bonus(a);
        let prio = priority_score(a, m, lat);
        let dec = decay_weight(prio, age);
        assert_eq!(got, format!("{err} {exp} {prio} {dec}"));
    }
}

#[test]
fn diff_srs_step_matches_lean() {
    let cases = [
        (0u64, 10u64, 0u64, 9u64, SrsOutcome::Clean),
        (0, 10, 0, 10, SrsOutcome::Clean),
        (3, 10, 1, 15, SrsOutcome::Clean),
        (4, 10, 2, 100, SrsOutcome::Clean),
        (3, 10, 1, 10, SrsOutcome::Mistake),
    ];
    for (r, due, lap, today, outcome) in cases {
        let tag = match outcome {
            SrsOutcome::Clean => "clean",
            SrsOutcome::Mistake => "mistake",
        };
        let got = run_oracle(&[
            "srs".into(),
            r.to_string(),
            due.to_string(),
            lap.to_string(),
            today.to_string(),
            tag.into(),
        ]);
        let next = step_card(
            SrsCard {
                rung: r,
                due_day: due,
                lapses: lap,
            },
            today,
            outcome,
        );
        assert_eq!(
            got,
            format!("{} {} {}", next.rung, next.due_day, next.lapses)
        );
    }
}

#[test]
fn diff_pace_step_matches_lean() {
    let cfg = PaceConfig::from_target_pct(98);
    let cases = [
        (0u64, 52u64, 9900u64),
        (60, 65, 9850),
        (60, 55, 9850),
        (60, 62, 9700),
        (60, 70, 9500),
        (1, 0, 8000),
        (120, 130, 9900),
    ];
    for (t, o, acc) in cases {
        let got = run_oracle(&[
            "pace".into(),
            t.to_string(),
            o.to_string(),
            acc.to_string(),
            cfg.min_acc_bps.to_string(),
            cfg.raise_acc_bps.to_string(),
        ]);
        let next = step_pace(t, o, acc, cfg);
        assert_eq!(got, next.to_string());
    }
}

#[test]
fn diff_apportion_matches_lean() {
    let specs = [
        ActivitySpec {
            id: 0,
            weight: 2000,
            min_sec: 90,
        },
        ActivitySpec {
            id: 1,
            weight: 2000,
            min_sec: 90,
        },
        ActivitySpec {
            id: 2,
            weight: 2200,
            min_sec: 90,
        },
        ActivitySpec {
            id: 3,
            weight: 1400,
            min_sec: 90,
        },
        ActivitySpec {
            id: 4,
            weight: 1400,
            min_sec: 90,
        },
    ];
    for budget in [450u64, 600, 900, 901, 1200] {
        let mut args = vec!["apportion".into(), budget.to_string()];
        for s in specs {
            args.push(format!("{}:{}:{}", s.id, s.weight, s.min_sec));
        }
        let got = run_oracle(&args);
        let slots = apportion(&specs, budget);
        let expected = slots
            .iter()
            .map(|s| format!("{}:{}", s.id, s.alloc))
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(got, expected);
    }
}

#[test]
fn diff_select_block_matches_lean() {
    let cands = [
        Candidate {
            id: 10,
            skill: 1,
            score: 900,
        },
        Candidate {
            id: 11,
            skill: 1,
            score: 850,
        },
        Candidate {
            id: 12,
            skill: 1,
            score: 800,
        },
        Candidate {
            id: 20,
            skill: 2,
            score: 750,
        },
        Candidate {
            id: 21,
            skill: 2,
            score: 700,
        },
        Candidate {
            id: 30,
            skill: 3,
            score: 600,
        },
    ];
    let mut args = vec!["select".into(), "6".into(), "2".into(), "2".into()];
    for c in cands {
        args.push(format!("{}:{}:{}", c.id, c.skill, c.score));
    }
    let got = run_oracle(&args);
    let chosen = select_block(&cands, 6, 2, 2);
    let expected = chosen
        .iter()
        .map(|c| c.id.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(got, expected);
}

#[test]
fn diff_ledger_with_auto_indent_and_delete_word_matches_lean() {
    // Multiline code: "fn f() {\n    x\n}" with 4 auto-indent spaces after '\n'
    let tokens = vec![
        TargetToken {
            ch: 'f',
            kind: TokenKind::Scored,
        },
        TargetToken {
            ch: 'n',
            kind: TokenKind::Scored,
        },
        TargetToken {
            ch: ' ',
            kind: TokenKind::Scored,
        },
        TargetToken {
            ch: 'a',
            kind: TokenKind::Scored,
        },
        TargetToken {
            ch: '\n',
            kind: TokenKind::Scored,
        },
        TargetToken {
            ch: ' ',
            kind: TokenKind::Indent,
        },
        TargetToken {
            ch: ' ',
            kind: TokenKind::Indent,
        },
        TargetToken {
            ch: 'x',
            kind: TokenKind::Scored,
        },
    ];
    let events = vec![
        LedgerEvent::Insert('f'),
        LedgerEvent::Insert('x'), // mistake on 'n'
        LedgerEvent::Insert('n'), // fix 'n'
        LedgerEvent::Insert(' '),
        LedgerEvent::Insert('a'),
        LedgerEvent::DeleteWord, // delete "a" — first_outcome stays immutable!
        LedgerEvent::Insert('a'),
        LedgerEvent::Insert('\n'), // auto-skips 2 indent spaces!
        LedgerEvent::Insert('x'),
    ];
    let active_us = 3_000_000u64;

    let mut ledger = Ledger::from_tokens(tokens.clone(), CorrectionMode::Required, false);
    ledger.add_active_us(active_us);
    for &ev in &events {
        ledger.step(ev);
    }

    let target_spec = tokens
        .iter()
        .map(|t| {
            let tag = match t.kind {
                TokenKind::Scored => "S",
                TokenKind::Indent => "I",
            };
            format!("{}:{}", tag, u32::from(t.ch))
        })
        .collect::<Vec<_>>()
        .join(",");
    let mut args = vec!["ledger".into(), target_spec, active_us.to_string()];
    for ev in &events {
        args.push(match ev {
            LedgerEvent::Insert(c) => format!("I:{}", u32::from(*c)),
            LedgerEvent::Backspace => "BS".into(),
            LedgerEvent::DeleteWord => "DW".into(),
            LedgerEvent::AutoIndent => "AI".into(),
        });
    }
    let got = run_oracle(&args);
    let expected = format!(
        "{} {} {} {} {} {}",
        ledger.cursor(),
        ledger.scored_units(),
        ledger.first_attempted(),
        ledger.first_correct(),
        accuracy_bps(ledger.first_correct(), ledger.first_attempted()),
        net_wpm_x10(ledger.first_correct(), active_us),
    );
    assert_eq!(got, expected);
    // Verify auto-indent spaces contributed 0 scored units (6 scored, 5 correct, 1 error on 'n')
    assert_eq!(ledger.scored_units(), 6);
    assert_eq!(ledger.first_attempted(), 6);
    assert_eq!(ledger.first_correct(), 5);
}

proptest! {
    #[test]
    fn prop_apportion_house_monotone(
        w0 in 1u64..5000,
        w1 in 1u64..5000,
        w2 in 1u64..5000,
        budget in 270u64..1800,
    ) {
        let specs = [
            ActivitySpec { id: 0, weight: w0, min_sec: 90 },
            ActivitySpec { id: 1, weight: w1, min_sec: 90 },
            ActivitySpec { id: 2, weight: w2, min_sec: 90 },
        ];
        let a = apportion(&specs, budget);
        let b = apportion(&specs, budget + 1);
        assert_eq!(a.iter().map(|s| s.alloc).sum::<u64>(), budget);
        assert_eq!(b.iter().map(|s| s.alloc).sum::<u64>(), budget + 1);
        for (sa, sb) in a.iter().zip(b.iter()) {
            assert!(sa.alloc <= sb.alloc, "house monotonicity violated");
        }
    }
}
