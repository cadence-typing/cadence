//! Pair report. All comparisons and lesson choices arrived in the snapshot.

use cadence_core::Micros;
use cadence_core::chunks::word_pairs::Role;
use cadence_core::word_window::{Distribution, Verdict, WordContext};
use cadence_engine::coaching::{Next, Reason, Report};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget, Wrap};

use crate::theme::{Palette, SemanticRole};

fn context(key: WordContext) -> &'static str {
    use WordContext::{
        LongEnd, LongInterior, LongStart, MediumEnd, MediumInterior, MediumStart, ShortEnd,
        ShortInterior, ShortStart,
    };
    match key {
        ShortStart => "start of 2–4 letter words",
        ShortInterior => "inside 2–4 letter words",
        ShortEnd => "end of 2–4 letter words",
        MediumStart => "start of 5–8 letter words",
        MediumInterior => "inside 5–8 letter words",
        MediumEnd => "end of 5–8 letter words",
        LongStart => "start of 9+ letter words",
        LongInterior => "inside 9+ letter words",
        LongEnd => "end of 9+ letter words",
    }
}

pub(crate) fn millis(gap: Micros) -> String {
    const MICROS_PER_MILLISECOND: u64 = 1_000;
    match gap.as_us().checked_div(MICROS_PER_MILLISECOND) {
        Some(0) => "<1".into(),
        Some(ms) => ms.to_string(),
        None => "—".into(),
    }
}

fn gaps(d: Distribution) -> String {
    d.gaps.map_or_else(
        || "No clean gaps".into(),
        |q| {
            format!(
                "Median {} ms · middle half {}–{} ms",
                millis(q.median),
                millis(q.lower),
                millis(q.upper)
            )
        },
    )
}

fn counts(label: &str, d: Distribution) -> String {
    format!(
        "{label}  {}/{} misses · {} sessions",
        d.misses, d.attempts, d.sessions
    )
}

fn support(d: Distribution) -> String {
    format!("{} clean gaps from {} sessions", d.timed, d.timed_sessions)
}

fn check(name: &str, d: Distribution) -> String {
    let gap = d.gaps.map_or_else(|| "—".into(), |q| millis(q.median));
    format!(
        "{name}  {}/{} misses · {} ms (n={})",
        d.misses, d.attempts, gap, d.timed
    )
}

pub(crate) fn conclusion(result: Verdict) -> &'static str {
    match result {
        Verdict::Unavailable | Verdict::Invalid => "Not enough matched evidence to compare checks.",
        Verdict::Compared {
            fewer_errors: true,
            faster: Some(true),
        } => "Lower miss rate and faster on this check.",
        Verdict::Compared {
            fewer_errors: true,
            faster: None | Some(false),
        } => "Lower miss rate on this check. No speed gain shown.",
        Verdict::Compared {
            fewer_errors: false,
            faster: Some(true),
        } => "Faster on this check, without losing accuracy.",
        Verdict::Compared {
            fewer_errors: false,
            faster: None | Some(false),
        } => "No improvement established by these checks.",
    }
}

pub(super) fn paint(buffer: &mut Buffer, area: Rect, report: &Report, palette: Palette) {
    let style = |role| {
        Style::default()
            .fg(palette.color(role))
            .bg(palette.color(SemanticRole::Background))
    };
    let accent = style(SemanticRole::Focus).add_modifier(Modifier::BOLD);
    let muted = style(SemanticRole::Muted);
    let normal = style(SemanticRole::Text);
    let minimum = report.minimum;
    let mut lines = Vec::new();
    if let Some(finding) = &report.finding {
        let selected = finding.selected;
        let pair = selected.comparison;
        let [a, b] = pair.target.map(cadence_core::TrainingChar::get);
        lines.push(Line::styled(
            format!("Pair coach · {a}{b} · {}", context(selected.context)),
            accent,
        ));
        lines.push(Line::styled(
            match selected.reason {
                Reason::Accuracy => "More first-pass misses than your similar pairs.",
                Reason::Timing => "Longer clean gaps than your similar pairs.",
            },
            normal,
        ));
        for (label, d) in [("Pair", pair.observed), ("Peers", pair.peers)] {
            lines.push(Line::styled(counts(label, d), normal));
            lines.push(Line::styled(format!("{} · n={}", gaps(d), d.timed), muted));
        }
        match finding.next {
            Next::Practise {
                role,
                support: so_far,
            } => {
                let name = match role {
                    Role::Baseline => "Before practice · baseline check",
                    Role::Drill => "Practise this pair in different words",
                    Role::FollowUp => "Later check · different words",
                    Role::Ordinary => "Ordinary practice",
                };
                lines.push(Line::styled(name, accent));
                if matches!(role, Role::Baseline | Role::FollowUp) {
                    lines.push(Line::styled(
                        format!(
                            "Check: {}/{} samples · {}/{} sessions",
                            so_far.count, minimum.count, so_far.sessions, minimum.sessions
                        ),
                        normal,
                    ));
                }
                lines.push(Line::styled(
                    "Enter starts your routine. No extra time.",
                    muted,
                ));
            }
            Next::Later => lines.push(Line::styled(
                "Check again on a later day, before more drills.",
                accent,
            )),
            Next::NoMaterial => lines.push(Line::styled(
                "No fresh matching words. Keep practising as usual.",
                accent,
            )),
            Next::Checked {
                before,
                after,
                verdict,
            } => {
                lines.push(Line::styled(check("Before", before), normal));
                lines.push(Line::styled(check("Later ", after), normal));
                lines.push(Line::styled(conclusion(verdict), accent));
            }
        }
        if area.height >= 12 {
            lines.push(Line::styled(
                format!("Pair: {}", support(pair.observed)),
                muted,
            ));
            lines.push(Line::styled(
                format!("Peers: {}", support(pair.peers)),
                muted,
            ));
        }
    } else {
        lines.push(Line::styled("Pair coach", accent));
        lines.push(Line::styled("No clear pair to practise yet.", normal));
        lines.push(Line::default());
        lines.push(Line::styled(
            "Complete daily words to build a comparison.",
            normal,
        ));
        lines.push(Line::styled(
            format!(
                "Each side needs {} tries across {} sessions.",
                minimum.count, minimum.sessions
            ),
            muted,
        ));
        lines.push(Line::styled(
            "Timing needs that many clean gaps separately.",
            muted,
        ));
        lines.push(Line::styled(
            "A correction never erases a first-pass miss.",
            muted,
        ));
    }
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(area, buffer);
}
