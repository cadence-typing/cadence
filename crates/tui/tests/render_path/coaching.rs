//! #113: exercise real command resolution, reducer, target and paint at 60×18.
use super::*;
use cadence_core::chunks::word_pairs::Role;
use cadence_core::word_window::{
    Comparison, Distribution, Quartiles, Support, Verdict, WordContext,
};
use cadence_core::{Micros, TextUnitIndex, WordId};
use cadence_engine::coaching::{Finding, Next, Reason, Recommendation, Report};
use cadence_engine::commands::Action;
use cadence_trainer::Lane;
use cadence_trainer::coaching::Designation;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const FLOOR: Support = Support {
    count: 20,
    sessions: 2,
};

fn measured(ms: u64) -> TestResult<Distribution> {
    Ok(Distribution {
        attempts: 24,
        sessions: 3,
        misses: 3,
        timed: 21,
        timed_sessions: 3,
        gaps: Some(Quartiles {
            lower: Micros::from_millis(110)?,
            median: Micros::from_millis(ms)?,
            upper: Micros::from_millis(218)?,
        }),
    })
}

fn ready(next: Option<Next>) -> TestResult<Engine> {
    let engine = words_engine(vec![slotted(&[("cat", 1, Lane::Target)])?])?;
    let target = [
        TrainingChar::new('i', Layout::Us)?,
        TrainingChar::new('n', Layout::Us)?,
    ];
    let selected = Recommendation {
        context: WordContext::ShortStart,
        reason: Reason::Timing,
        comparison: Comparison {
            target,
            observed: measured(184)?,
            peers: measured(139)?,
        },
    };
    let prepared = if let Some(Next::Practise { role, .. }) = next {
        let mut exercise = slotted(&[("ink", 2, Lane::Target)])?;
        exercise.words[0].designation = Some(Designation {
            word: WordId::new(2)?,
            second: TextUnitIndex::new(1)?,
            target,
            role,
        });
        Some(vec![exercise])
    } else {
        None
    };
    Ok(engine.with_pair_report(
        Report {
            minimum: FLOOR,
            finding: next.map(|next| Finding { selected, next }),
        },
        prepared,
    )?)
}

fn target(engine: &Engine) -> TestResult<String> {
    let ScreenView::Practice { spans, .. } = engine.prepare(MonoTick::from_us(100)).screen else {
        return Err("expected practice".into());
    };
    Ok(spans.into_iter().map(UnitSpan::cell_char).collect())
}

#[test]
fn one_pass_requires_deliberate_acceptance_and_escape_leaves_today_alone() -> TestResult {
    let offer = Some(Next::Practise {
        role: Role::Baseline,
        support: Support {
            count: 6,
            sessions: 1,
        },
    });
    let mut engine = ready(offer)?;
    assert!(engine.offers(Action::PairReport));
    assert!(!engine.offers(Action::BeginCoached));
    engine.reduce(envelope(1, 1, content('c')));
    assert!(engine.offers(Action::BeginCoached));
    assert!(!engine.offers(Action::Begin));
    for palette in [
        Palette::terminal(),
        Palette::cadence_dark(),
        Palette::cadence_light(),
    ] {
        let area = Rect::new(0, 0, 60, 18);
        let mut buffer = Buffer::empty(area);
        let mut rows = vec![LineRendition::Normal; 18];
        paint(
            &mut buffer,
            area,
            &engine.prepare(MonoTick::from_us(1)),
            palette,
            &mut rows,
        );
        let frame = screen_text(&buffer);
        for text in [
            "Pair coach · in",
            "Longer clean gaps",
            "3/24 misses",
            "3 sessions",
            "184 ms",
            "110–218 ms",
            "139 ms",
            "n=21",
            "baseline check",
            "6/20",
            "Enter",
            "Esc",
        ] {
            assert!(frame.contains(text), "missing {text}:\n{frame}");
        }
    }
    let mut declined = ready(offer)?;
    declined.reduce(envelope(1, 1, content('c')));
    declined.reduce(envelope(2, 2, EventKind::Key(Key::Escape)));
    declined.reduce(envelope(3, 3, EventKind::Key(Key::Enter)));
    assert_eq!(target(&declined)?, "cat");
    engine.reduce(envelope(2, 2, EventKind::Key(Key::Enter)));
    assert_eq!(target(&engine)?, "ink");
    let labelled = render(&engine, 2, 60, 18);
    assert!(labelled.contains("Baseline check"), "{labelled}");
    assert!(!engine.offers(Action::PairReport));
    for (i, c) in (3..).zip("ink".chars()) {
        engine.reduce(envelope(i, i, content(c)));
    }
    assert!(engine.list_wrapped());
    assert!(!render(&engine, 6, 60, 18).contains("Baseline check"));
    assert_eq!(target(&engine)?, "cat");
    Ok(())
}

#[test]
fn progress_has_the_same_read_only_report_and_never_hints_at_an_unavailable_drill() -> TestResult {
    let checked = Next::Checked {
        before: measured(184)?,
        after: measured(139)?,
        verdict: Verdict::Compared {
            fewer_errors: false,
            faster: Some(false),
        },
    };
    for (next, expected) in [
        (None, "Each side needs 20 tries"),
        (Some(Next::Later), "later day"),
        (Some(Next::NoMaterial), "No fresh"),
        (Some(checked), "No improvement established"),
    ] {
        let mut engine = ready(next)?;
        engine.reduce(envelope(1, 1, EventKind::Key(Key::BackTab)));
        engine.reduce(envelope(2, 2, EventKind::Command(Action::PairReport)));
        let frame = render(&engine, 2, 60, 18);
        assert!(frame.contains(expected), "{frame}");
        assert!(!engine.offers(Action::BeginCoached));
        assert!(!frame.contains("practise this pair"));
        engine.reduce(envelope(3, 3, EventKind::Key(Key::Escape)));
        assert_eq!(
            engine.prepare(MonoTick::from_us(3)).destination.selected,
            cadence_engine::commands::Destination::Progress
        );
    }
    Ok(())
}
