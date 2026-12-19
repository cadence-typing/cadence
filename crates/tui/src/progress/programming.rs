//! Compact non-colour presentation of comparable programming attempts.
use super::{Buffer, Line, Modifier, Palette, Paragraph, Rect, Role, Widget, style};
use crate::coaching::millis;
use cadence_core::code::Mode;
use cadence_core::word_window::{Distribution, PAIR_CAPACITY, Verdict};
use cadence_engine::progress::Page;

fn row(label: &str, d: Distribution) -> String {
    let gaps = d.gaps.map_or_else(
        || "—".to_owned(),
        |q| {
            format!(
                "{} [{}–{}]",
                millis(q.median),
                millis(q.lower),
                millis(q.upper)
            )
        },
    );
    let excluded = d
        .attempts
        .checked_sub(d.timed)
        .map_or_else(|| "—".to_owned(), |n| n.to_string());
    let correct = d
        .attempts
        .checked_sub(d.misses)
        .map_or_else(|| "—".to_owned(), |n| n.to_string());
    format!(
        "{label:<7} {correct:>3}/{:<3} {:>3} {:>4}/{:<3} {excluded:>3}  {gaps}",
        d.attempts, d.sessions, d.timed, d.timed_sessions
    )
}

pub(super) fn paint(buffer: &mut Buffer, area: Rect, page: Option<&Page>, palette: Palette) {
    let text = style(palette, Role::Text);
    let muted = style(palette, Role::Muted);
    let strong = style(palette, Role::Focus).add_modifier(Modifier::BOLD);
    let Some(p) = page else {
        Paragraph::new("Choose a keyboard layout first. Esc returns to Progress.")
            .style(text)
            .render(area, buffer);
        return;
    };
    let mode = match p.mode {
        Mode::Daily => "daily",
        Mode::Pack => "standalone",
        Mode::Track => "explicit track",
    };
    let detail = p.pair;
    let [a, b] = detail.direction.units.map(char::from);
    let condition = match detail.verdict {
        Verdict::Invalid => "Invalid evidence · no comparison",
        Verdict::Unavailable => "Not enough matched checks on separate days.",
        Verdict::Compared {
            fewer_errors: true, ..
        } => "Lower miss rate on the later check.",
        Verdict::Compared {
            fewer_errors: false,
            ..
        } => "No lower miss rate on the later check.",
    };
    let retired = if p.restored {
        "Fresh checks disabled after restore".to_owned()
    } else if detail.reserved == 0 {
        "No reserved set for this pair".to_owned()
    } else {
        format!(
            "{}/{} check IDs retired across modes · not scores",
            detail.retired, detail.reserved
        )
    };
    let lines = vec![
        Line::styled(
            format!(
                "Programming · {} · {mode} · {} layout",
                p.track.label(),
                p.layout.key()
            ),
            strong,
        ),
        Line::styled(
            format!(
                "{} of last {} live sessions · newest {PAIR_CAPACITY} per row",
                p.visited, p.horizon
            ),
            muted,
        ),
        Line::styled(
            format!("{a}{b} in {} · current bank only", detail.direction.context),
            text.add_modifier(Modifier::BOLD),
        ),
        Line::styled(
            "        Right   Ses Clean/Ses Out  Mid [middle half] ms",
            muted,
        ),
        Line::styled(row("Mixed", detail.mixed), text),
        Line::styled(row("Before", detail.before), text),
        Line::styled(row("Drill", detail.drill), text),
        Line::styled(row("Later", detail.later), text),
        Line::styled(
            "Right: first pass · Ses: sessions · Out: excluded gaps",
            muted,
        ),
        Line::styled(
            format!(
                "Checks need {} tries in {} sessions per side.",
                p.minimum.count, p.minimum.sessions
            ),
            muted,
        ),
        Line::styled(condition, text),
        Line::styled(
            retired,
            if p.restored {
                style(palette, Role::Warning)
            } else {
                muted
            },
        ),
    ];
    Paragraph::new(lines).render(area, buffer);
}
