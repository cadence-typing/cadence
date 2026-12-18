//! Programming results are a separate series, even in a daily plan.
use crate::coaching::{conclusion, millis};
use cadence_core::word_window::{Distribution, Stage};
use cadence_engine::coaching::Reason;
use cadence_engine::programming::{Activity, Finding, Report};
use cadence_engine::summary::{percent_label, track_accuracy};
use cadence_engine::view::PreparedView;

fn pair(found: Finding) -> String {
    let [a, b] = found.direction.units;
    format!("{}{}", char::from(a), char::from(b))
}

pub(super) fn title(report: Report) -> String {
    let Some(found) = report.finding else {
        return "Mixed sample · no clear focus yet".into();
    };
    let label = match (report.activity, found.stage) {
        (Activity::Unavailable, _) => "No fresh check available",
        (Activity::Check, Stage::Baseline) => "Baseline check",
        (Activity::Check, _) => "Later check",
        (Activity::Drill, _) => "Targeted drill",
        (Activity::Review, Stage::Wait) => "Check on a later day",
        (Activity::Review, _) => "Checks complete",
        (Activity::Mixed, _) => "Mixed sample",
    };
    format!(
        "Code · {} in {} · {label}",
        pair(found),
        found.direction.context
    )
}

pub(super) fn reason(found: Finding) -> String {
    let own = found.observed;
    let peers = found.peers;
    let median = |d: Distribution| d.gaps.map_or_else(|| "—".into(), |q| millis(q.median));
    match found.reason {
        Reason::Accuracy => format!(
            "{} · {}/{} misses · other pairs {}/{}",
            pair(found),
            own.misses,
            own.attempts,
            peers.misses,
            peers.attempts
        ),
        Reason::Timing => format!(
            "{} · {} ms median · other pairs {} ms",
            pair(found),
            median(own),
            median(peers)
        ),
    }
}

fn check(label: &str, d: Distribution) -> String {
    let gap = d.gaps.map_or_else(
        || "no clean gaps".into(),
        |q| {
            format!(
                "{} ms [{}–{}]",
                millis(q.median),
                millis(q.lower),
                millis(q.upper)
            )
        },
    );
    let excluded = d
        .attempts
        .checked_sub(d.timed)
        .map_or_else(|| "—".into(), |n| n.to_string());
    format!(
        "{label} {}/{} misses · {gap} · {excluded} excluded",
        d.misses, d.attempts
    )
}

pub(super) fn results(view: &PreparedView) -> Vec<String> {
    use cadence_core::code::Partition;
    let Some(report) = view.programming else {
        return Vec::new();
    };
    let Some(row) = view
        .summary_reports
        .iter()
        .find(|row| row.track.partition() == Partition::Code(report.language))
    else {
        return Vec::new();
    };
    let accuracy = track_accuracy(row)
        .ok()
        .flatten()
        .map_or_else(|| "—".into(), percent_label);
    let mut lines = vec![
        format!(
            "{} · {accuracy} first pass · {} shown · {} targeted",
            row.track.label(),
            report.shown,
            report.targeted
        ),
        title(report),
    ];
    if let Some(found) = report.finding {
        if found.stage == Stage::Finished {
            lines.push(conclusion(found.verdict).to_owned());
            lines.push(check("Before", found.before));
            lines.push(check("Later", found.after));
            lines.push(format!(
                "Clean gaps · {} before · {} later",
                found.before.timed, found.after.timed
            ));
        } else {
            lines.push(reason(found));
            lines.push(check("Mixed", found.observed));
            lines.push(format!(
                "{} tries in {} sessions · {} clean in {}",
                found.observed.attempts,
                found.observed.sessions,
                found.observed.timed,
                found.observed.timed_sessions
            ));
        }
    }
    lines
}
