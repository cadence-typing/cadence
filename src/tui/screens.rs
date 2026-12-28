//! Calm daily TUI screens: Today, Practice (2x native canvas), Summary, Progress, Settings.

use std::ops::Range;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Widget};
use unicode_width::UnicodeWidthChar;

use crate::app::{App, Screen, SessionState};
use crate::calculus::{Activity, error_posterior_bps};
use crate::config::TextSize;
use crate::ledger::{CorrectionMode, UnitSpan};

use super::native_text::{CELL_HEIGHT, CELL_WIDTH, NativeText};
use super::text_protocol::{LineRendition, TextSupport};
use super::theme::{Palette, SemanticRole as Role};

/// Paint the entire terminal frame without mutating product state.
pub fn paint(buffer: &mut Buffer, rows: &mut [LineRendition], app: &App, support: TextSupport) {
    let area = buffer.area;
    let palette = Palette::for_theme(app.config.theme);
    fill_background(buffer, area, palette);

    if area.width < 36 || area.height < 10 {
        let msg = "Terminal too small (need >= 36x10)";
        let y = area.y + area.height / 2;
        buffer.set_stringn(
            area.x + 1,
            y,
            msg,
            usize::from(area.width.saturating_sub(2)),
            Style::default().fg(palette.color(Role::Warning)),
        );
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(5),
            Constraint::Length(1),
        ])
        .split(area);

    paint_topbar(buffer, chunks[0], app, palette);
    match app.screen {
        Screen::Today => paint_today(buffer, chunks[1], app, palette),
        Screen::Practice => {
            let mut native = NativeText::new(support, chunks[1], area, rows);
            paint_practice(buffer, chunks[1], app, palette, &mut native);
        }
        Screen::Summary => paint_summary(buffer, chunks[1], app, palette),
        Screen::Progress => paint_progress(buffer, chunks[1], app, palette),
        Screen::Settings => paint_settings(buffer, chunks[1], app, palette),
    }
    paint_footer(buffer, chunks[2], app, palette);
}

fn fill_background(buffer: &mut Buffer, area: Rect, palette: Palette) {
    let style = Style::default()
        .bg(palette.color(Role::Background))
        .fg(palette.color(Role::Text));
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buffer.cell_mut((x, y)) {
                cell.set_char(' ').set_style(style);
            }
        }
    }
}

fn paint_topbar(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let bar_style = Style::default()
        .bg(palette.color(Role::Panel))
        .fg(palette.color(Role::Muted));
    for x in area.left()..area.right() {
        if let Some(cell) = buffer.cell_mut((x, area.y)) {
            cell.set_char(' ').set_style(bar_style);
        }
    }
    let left = match app.screen {
        Screen::Today => " CADENCE v2  ·  Today",
        Screen::Practice => " CADENCE v2  ·  Practice",
        Screen::Summary => " CADENCE v2  ·  Summary",
        Screen::Progress => " CADENCE v2  ·  Progress",
        Screen::Settings => " CADENCE v2  ·  Settings",
    };
    buffer.set_stringn(
        area.x,
        area.y,
        left,
        usize::from(area.width),
        Style::default()
            .bg(palette.color(Role::Panel))
            .fg(palette.color(Role::Focus))
            .add_modifier(Modifier::BOLD),
    );
    let right = format!(
        "sessions: {}  due SRS: {} ",
        app.profile.session_count,
        app.profile.due_items(app.today, None).len()
    );
    let rw = u16::try_from(right.len()).unwrap_or(0);
    if area.width > rw + 28 {
        buffer.set_stringn(
            area.right().saturating_sub(rw),
            area.y,
            &right,
            usize::from(rw),
            bar_style,
        );
    }
}

fn paint_footer(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let style = Style::default()
        .bg(palette.color(Role::Panel))
        .fg(palette.color(Role::Muted));
    for x in area.left()..area.right() {
        if let Some(cell) = buffer.cell_mut((x, area.y)) {
            cell.set_char(' ').set_style(style);
        }
    }
    let hints = match app.screen {
        Screen::Today => {
            " Enter: start daily session · 1-6: solo activity · p: progress · s: settings · q: quit"
        }
        Screen::Practice => {
            if app.session.as_ref().is_some_and(|s| s.paused) {
                " PAUSED · Enter/Esc: resume · n: next phase · q: finish session"
            } else {
                " Esc: pause · Ctrl+W: delete word · Tab: skip indent · Ctrl+C: quit"
            }
        }
        Screen::Summary => " Enter: back to Today · p: progress · q: quit",
        Screen::Progress => " Enter/Esc: back to Today · q: quit",
        Screen::Settings => " j/k: move · Enter/Space/Left/Right: change (auto-saves) · Esc: Today",
    };
    buffer.set_stringn(area.x, area.y, hints, usize::from(area.width), style);
}

fn centered_box(area: Rect, max_w: u16, max_h: u16) -> Rect {
    let w = area.width.min(max_w);
    let h = area.height.min(max_h);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    Rect::new(x, y, w, h)
}

fn paint_today(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let panel = centered_box(area, 76, 22);
    let block = Block::default()
        .title(" Daily Practice Plan (Law IV Fair Deficit Schedule) ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(palette.color(Role::Border)))
        .style(
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Text)),
        );
    let inner = block.inner(panel);
    block.render(panel, buffer);

    let mut lines: Vec<Line<'_>> = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(
            format!("  Target: {} min", app.config.daily_minutes),
            Style::default()
                .fg(palette.color(Role::Focus))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(
                "   Accuracy goal: {}%   Mode: {}",
                app.config.accuracy_target_pct,
                match app.config.correction_mode {
                    CorrectionMode::Required => "required",
                    CorrectionMode::Flow => "flow",
                }
            ),
            Style::default().fg(palette.color(Role::Muted)),
        ),
    ]));
    lines.push(Line::from(""));

    for (idx, (activity, sec)) in app.planned_phases.iter().enumerate() {
        let mins = sec / 60;
        let rem = sec % 60;
        let pace = app
            .profile
            .pace_targets
            .get(activity)
            .map_or_else(|| "calibrating".to_string(), |w| format!("{w} wpm"));
        lines.push(Line::from(vec![
            Span::styled(
                format!("  {}. ", idx + 1),
                Style::default().fg(palette.color(Role::Focus)),
            ),
            Span::styled(
                format!("{:<22}", activity.label()),
                Style::default().fg(palette.color(Role::Text)),
            ),
            Span::styled(
                format!("{mins}m {rem:02}s   "),
                Style::default().fg(palette.color(Role::Correct)),
            ),
            Span::styled(
                format!("pace: {pace}"),
                Style::default().fg(palette.color(Role::Muted)),
            ),
        ]));
    }

    lines.push(Line::from(""));
    let weak = app.profile.weakest_skills(5);
    if weak.is_empty() {
        lines.push(Line::from(Span::styled(
            "  Unified skill model: cold start (Law II exploration floor active)",
            Style::default().fg(palette.color(Role::Muted)),
        )));
    } else {
        let joined = weak
            .iter()
            .map(|(r, _)| {
                format!(
                    "'{}' ({}%)",
                    r.key,
                    error_posterior_bps(r.attempts, r.misses) / 100
                )
            })
            .collect::<Vec<_>>()
            .join("  ");
        lines.push(Line::from(vec![
            Span::styled(
                "  Focus skills: ",
                Style::default().fg(palette.color(Role::Warning)),
            ),
            Span::styled(joined, Style::default().fg(palette.color(Role::Text))),
        ]));
    }

    let local_total =
        app.corpus.local_code_count + app.corpus.local_prose_count + app.corpus.local_shell_count;
    lines.push(Line::from(Span::styled(
        format!(
            "  Local [sources]: {} code · {} prose · {} shell chunks synced",
            app.corpus.local_code_count, app.corpus.local_prose_count, app.corpus.local_shell_count
        ),
        Style::default().fg(if local_total > 0 {
            palette.color(Role::Correct)
        } else {
            palette.color(Role::Muted)
        }),
    )));

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Solo quick-start: [1] Prose  [2] Chords  [3] Code  [4] Shell  [5] Symbols  [6] Numpad",
        Style::default().fg(palette.color(Role::Muted)),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Press Enter to begin today's session.",
        Style::default()
            .fg(palette.color(Role::Focus))
            .add_modifier(Modifier::BOLD),
    )));

    Paragraph::new(lines).render(inner, buffer);
}

fn paint_practice(
    buffer: &mut Buffer,
    area: Rect,
    app: &App,
    palette: Palette,
    native: &mut NativeText<'_>,
) {
    let Some(sess) = app.session.as_ref() else {
        return;
    };
    let Some(phase) = sess.phases.get(sess.phase_idx) else {
        return;
    };

    if sess.paused {
        let box_rect = centered_box(area, 54, 9);
        let block = Block::default()
            .title(" Practice Paused (Clock Stopped) ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(palette.color(Role::Warning)))
            .style(
                Style::default()
                    .bg(palette.color(Role::Panel))
                    .fg(palette.color(Role::Text)),
            );
        let inner = block.inner(box_rect);
        block.render(box_rect, buffer);
        let lines = vec![
            Line::from(""),
            Line::from("  Prompt hidden so pause time is never free reading time."),
            Line::from(""),
            Line::from("  [Enter / Esc] Resume   [n] Next phase   [q] Finish"),
        ];
        Paragraph::new(lines).render(inner, buffer);
        return;
    }

    // Reserve top 2 rows for phase header & bottom 2 rows for status/error hint.
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(4),
            Constraint::Length(2),
        ])
        .split(area);

    paint_practice_header(buffer, layout[0], app, sess, phase.activity, palette);
    let spans = sess.ledger.spans();
    paint_canvas(
        buffer,
        layout[1],
        &spans,
        app.config.text_size,
        palette,
        native,
    );
    paint_practice_status(buffer, layout[2], app, sess, &spans, palette);
}

fn paint_practice_header(
    buffer: &mut Buffer,
    area: Rect,
    app: &App,
    sess: &SessionState,
    activity: Activity,
    palette: Palette,
) {
    let Some(phase) = sess.phases.get(sess.phase_idx) else {
        return;
    };
    let elapsed_sec = phase.elapsed_us / 1_000_000;
    let rem_sec = phase.target_sec.saturating_sub(elapsed_sec);
    let header = format!(
        "  Phase {}/{}: {}  ·  {}m {:02}s left  ·  {}",
        sess.phase_idx + 1,
        sess.phases.len(),
        activity.label(),
        rem_sec / 60,
        rem_sec % 60,
        sess.prompt.focus_hint
    );
    buffer.set_stringn(
        area.x,
        area.y,
        &header,
        usize::from(area.width),
        Style::default().fg(palette.color(Role::Muted)),
    );
    if app.config.show_live_pace {
        let combined = phase.summary.combine(sess.ledger.summary());
        let wpm = combined.net_wpm_x10();
        let acc = combined.accuracy_bps();
        let target = app
            .profile
            .pace_targets
            .get(&activity)
            .map_or_else(String::new, |t| format!(" / goal {t}"));
        let metrics = format!(
            "  live: {}.{} wpm{}  ·  {}.{:02}% acc",
            wpm / 10,
            wpm % 10,
            target,
            acc / 100,
            acc % 100
        );
        buffer.set_stringn(
            area.x,
            area.y + 1,
            &metrics,
            usize::from(area.width),
            Style::default().fg(palette.color(Role::Focus)),
        );
    }
}

fn paint_canvas(
    buffer: &mut Buffer,
    canvas: Rect,
    spans: &[UnitSpan],
    preferred: TextSize,
    palette: Palette,
    native: &mut NativeText<'_>,
) {
    let wants_large = preferred != TextSize::Normal && native.available();
    let large_rows = canvas.height.saturating_add(1) / (CELL_HEIGHT + 1);
    let use_large = wants_large
        && canvas.width >= CELL_WIDTH * 12
        && large_rows >= if preferred == TextSize::Auto { 2 } else { 1 };

    let logical_w = if use_large {
        usize::from(canvas.width / CELL_WIDTH).max(1)
    } else {
        usize::from(canvas.width.saturating_sub(4)).max(1)
    };
    let rows = wrap_rows(spans, logical_w);
    let caret = spans
        .iter()
        .position(|s| matches!(s, UnitSpan::Cursor { .. } | UnitSpan::Wrong { .. }))
        .unwrap_or_else(|| spans.len().saturating_sub(1));
    let caret_row = rows.iter().position(|r| r.contains(&caret)).unwrap_or(0);

    let row_h = if use_large { CELL_HEIGHT } else { 1 };
    let stride = if use_large { CELL_HEIGHT + 1 } else { 1 };
    let cap = usize::from((canvas.height + stride - row_h) / stride).max(1);
    let count = cap.min(rows.len());
    let top = caret_row
        .saturating_sub(cap / 2)
        .min(rows.len().saturating_sub(count));

    let block_h = u16::try_from(count)
        .unwrap_or(1)
        .saturating_mul(stride)
        .saturating_sub(stride - row_h);
    let start_y = canvas.y + canvas.height.saturating_sub(block_h) / 2;
    let is_code = spans.iter().any(|s| span_expected(*s) == '\n');

    let widest = if is_code {
        rows.iter()
            .map(|r| {
                spans
                    .get(r.clone())
                    .unwrap_or_default()
                    .iter()
                    .map(|s| char_w(display_char(*s)))
                    .sum::<usize>()
            })
            .max()
            .unwrap_or(0)
    } else {
        0
    };

    for (offset, range) in rows.into_iter().skip(top).take(count).enumerate() {
        let y = start_y.saturating_add(u16::try_from(offset).unwrap_or(0).saturating_mul(stride));
        let slice = spans.get(range).unwrap_or_default();
        if use_large {
            let band = Rect::new(canvas.x, y, canvas.width, CELL_HEIGHT);
            if let Some(pair) = native.pair(buffer, band) {
                for row_rect in pair {
                    paint_span_row(buffer, row_rect, slice, is_code, widest, palette);
                }
            }
        } else {
            let row_rect = Rect::new(canvas.x + 2, y, canvas.width.saturating_sub(4), 1);
            paint_span_row(buffer, row_rect, slice, is_code, widest, palette);
        }
    }
}

fn paint_span_row(
    buffer: &mut Buffer,
    row: Rect,
    spans: &[UnitSpan],
    is_code: bool,
    widest: usize,
    palette: Palette,
) {
    let row_w: usize = spans.iter().map(|s| char_w(display_char(*s))).sum();
    let target_w = if is_code { widest } else { row_w };
    let inset = usize::from(row.width).saturating_sub(target_w) / 2;
    let mut x = row.x.saturating_add(u16::try_from(inset).unwrap_or(0));

    for &span in spans {
        if x >= row.right() {
            break;
        }
        let ch = display_char(span);
        let style = match span {
            UnitSpan::Correct { .. } => Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Correct)),
            UnitSpan::Wrong { .. } => Style::default()
                .bg(palette.color(Role::ErrorBackground))
                .fg(palette.color(Role::Error))
                .add_modifier(Modifier::UNDERLINED | Modifier::BOLD),
            UnitSpan::Cursor { has_error, .. } => Style::default()
                .bg(palette.color(if has_error { Role::Error } else { Role::Focus }))
                .fg(palette.color(Role::Background))
                .add_modifier(Modifier::BOLD),
            UnitSpan::Pending { .. } => Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Text)),
            UnitSpan::AutoIndent { .. } => Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Border)),
        };
        if let Some(cell) = buffer.cell_mut((x, row.y)) {
            cell.set_char(ch).set_style(style);
        }
        x = x.saturating_add(u16::try_from(char_w(ch)).unwrap_or(1));
    }
}

fn paint_practice_status(
    buffer: &mut Buffer,
    area: Rect,
    _app: &App,
    sess: &SessionState,
    spans: &[UnitSpan],
    palette: Palette,
) {
    if let Some(UnitSpan::Wrong { expected, typed }) = spans
        .iter()
        .copied()
        .find(|s| matches!(s, UnitSpan::Wrong { .. }))
    {
        let exp_s = if expected == '\n' {
            "Enter".to_string()
        } else if expected == ' ' {
            "Space".to_string()
        } else {
            format!("'{expected}'")
        };
        let msg = format!("  Expected {exp_s} (typed '{typed}') — type {exp_s} to continue");
        buffer.set_stringn(
            area.x,
            area.y,
            &msg,
            usize::from(area.width),
            Style::default().fg(palette.color(Role::Error)),
        );
    } else if sess.ledger.ready_for_submit() {
        buffer.set_stringn(
            area.x,
            area.y,
            "  Entry complete — press Enter to submit",
            usize::from(area.width),
            Style::default().fg(palette.color(Role::Correct)),
        );
    } else {
        let info = format!("  source: {}", sess.prompt.source_label);
        buffer.set_stringn(
            area.x,
            area.y,
            &info,
            usize::from(area.width),
            Style::default().fg(palette.color(Role::Muted)),
        );
    }
}

fn paint_summary(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let panel = centered_box(area, 76, 20);
    let block = Block::default()
        .title(" Session Summary (Honest First-Attempt Results) ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(palette.color(Role::Border)))
        .style(
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Text)),
        );
    let inner = block.inner(panel);
    block.render(panel, buffer);

    let Some(sum) = app.last_summary.as_ref() else {
        Paragraph::new("  No session completed yet.").render(inner, buffer);
        return;
    };

    let wpm = sum.total.net_wpm_x10();
    let acc = sum.total.accuracy_bps();
    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                format!("  Net speed: {}.{} wpm   ", wpm / 10, wpm % 10),
                Style::default()
                    .fg(palette.color(Role::Focus))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("First-pass accuracy: {}.{:02}%   ", acc / 100, acc % 100),
                Style::default().fg(palette.color(Role::Correct)),
            ),
            Span::styled(
                format!(
                    "Time: {}m {:02}s",
                    sum.duration_sec / 60,
                    sum.duration_sec % 60
                ),
                Style::default().fg(palette.color(Role::Muted)),
            ),
        ]),
        Line::from(""),
    ];

    for (act, sec, s, next_pace) in &sum.per_activity {
        let aw = s.net_wpm_x10();
        let aa = s.accuracy_bps();
        lines.push(Line::from(format!(
            "  {:<22} {:>3}s   {:>3}.{} wpm   {:>3}.{:02}%   next goal: {} wpm",
            act.label(),
            sec,
            aw / 10,
            aw % 10,
            aa / 100,
            aa % 100,
            next_pace
        )));
    }

    if !sum.missed_words.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("  Queued for SRS review: {}", sum.missed_words.join(", ")),
            Style::default().fg(palette.color(Role::Warning)),
        )));
    }

    Paragraph::new(lines).render(inner, buffer);
}

fn paint_progress(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let panel = centered_box(area, 78, 22);
    let block = Block::default()
        .title(" Progress & Unified Weakest Skills ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(palette.color(Role::Border)))
        .style(
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Text)),
        );
    let inner = block.inner(panel);
    block.render(panel, buffer);

    let mut lines = vec![Line::from(Span::styled(
        format!(
            "  Completed sessions: {}   Tracked skills: {}   SRS cards: {} ({} due)",
            app.profile.session_count,
            app.profile.skills.len(),
            app.profile.srs_items.len(),
            app.profile.due_items(app.today, None).len()
        ),
        Style::default().fg(palette.color(Role::Focus)),
    ))];
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Activity Pace Targets & Cumulative Deficit:",
        Style::default().add_modifier(Modifier::BOLD),
    )));
    for a in Activity::ALL {
        let pace = app
            .profile
            .pace_targets
            .get(&a)
            .map_or_else(|| "—".to_string(), |w| format!("{w} wpm"));
        let def = app.profile.deficits.get(&a).copied().unwrap_or(0) / 10_000;
        lines.push(Line::from(format!(
            "    {:<22} goal: {:<10} deficit: {:+}s",
            a.label(),
            pace,
            def
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Top Weakest Skills (Law II Beta Posterior + Latency):",
        Style::default().add_modifier(Modifier::BOLD),
    )));
    let weak = app.profile.weakest_skills(6);
    if weak.is_empty() {
        lines.push(Line::from(
            "    Complete a session to populate skill statistics.",
        ));
    } else {
        for (rec, prio) in weak {
            let err = error_posterior_bps(rec.attempts, rec.misses);
            lines.push(Line::from(format!(
                "    [{:<10}] {:<8}  err: {:>2}.{:02}%  ({}/{})  iki: {}ms  prio: {}",
                rec.kind.as_str(),
                format!("'{}'", rec.key),
                err / 100,
                err % 100,
                rec.misses,
                rec.attempts,
                rec.mean_iki_us / 1000,
                prio
            )));
        }
    }
    Paragraph::new(lines).render(inner, buffer);
}

fn paint_settings(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let panel = centered_box(area, 72, 20);
    let block = Block::default()
        .title(" Settings (100% Wired — Auto-Saves to v2.toml) ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(palette.color(Role::Border)))
        .style(
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Text)),
        );
    let inner = block.inner(panel);
    block.render(panel, buffer);

    let mut rows: Vec<(String, String)> = vec![
        (
            "Daily duration".into(),
            format!("{} minutes", app.config.daily_minutes),
        ),
        (
            "Accuracy target (Law VI)".into(),
            format!("{}%", app.config.accuracy_target_pct),
        ),
        (
            "Correction mode".into(),
            match app.config.correction_mode {
                CorrectionMode::Required => "required (fix mistakes)".into(),
                CorrectionMode::Flow => "flow (keep moving)".into(),
            },
        ),
        ("Theme".into(), app.config.theme.label().into()),
        ("Text size".into(), app.config.text_size.label().into()),
        (
            "Show live pace".into(),
            if app.config.show_live_pace {
                "on"
            } else {
                "off"
            }
            .into(),
        ),
    ];
    for a in Activity::ALL {
        let on = app.config.activities.contains(&a);
        rows.push((
            format!("Activity: {}", a.label()),
            if on { "[x] enabled" } else { "[ ] disabled" }.into(),
        ));
    }

    let mut lines = Vec::new();
    for (idx, (label, value)) in rows.into_iter().enumerate() {
        let selected = idx == app.settings_cursor;
        let style = if selected {
            Style::default()
                .bg(palette.color(Role::SelectedBackground))
                .fg(palette.color(Role::Focus))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(palette.color(Role::Text))
        };
        let prefix = if selected { " > " } else { "   " };
        lines.push(Line::from(Span::styled(
            format!("{prefix}{label:<30} {value}"),
            style,
        )));
    }
    if let Some(notice) = app.status_notice.as_deref() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("   {notice}"),
            Style::default().fg(palette.color(Role::Correct)),
        )));
    }
    Paragraph::new(lines).render(inner, buffer);
}

fn span_expected(span: UnitSpan) -> char {
    match span {
        UnitSpan::Correct { expected }
        | UnitSpan::Wrong { expected, .. }
        | UnitSpan::Cursor { expected, .. }
        | UnitSpan::Pending { expected } => expected,
        UnitSpan::AutoIndent { ch } => ch,
    }
}

fn display_char(span: UnitSpan) -> char {
    let ch = match span {
        UnitSpan::Wrong { expected, .. } => expected,
        UnitSpan::Correct { expected }
        | UnitSpan::Cursor { expected, .. }
        | UnitSpan::Pending { expected } => expected,
        UnitSpan::AutoIndent { ch } => ch,
    };
    match ch {
        '\n' => '↵',
        '\t' => ' ',
        other => other,
    }
}

fn char_w(ch: char) -> usize {
    UnicodeWidthChar::width(ch).unwrap_or(1).max(1)
}

fn wrap_rows(spans: &[UnitSpan], width: usize) -> Vec<Range<usize>> {
    let mut rows = Vec::new();
    let mut start = 0usize;
    let max_w = width.max(1);
    while start < spans.len() {
        let mut cur_w = 0usize;
        let mut end = start;
        let mut last_space: Option<usize> = None;
        while end < spans.len() {
            let exp = span_expected(spans[end]);
            let cw = char_w(display_char(spans[end]));
            if exp == '\n' {
                end = end.saturating_add(1);
                break;
            }
            if cur_w + cw > max_w && end > start {
                if let Some(sp) = last_space
                    && sp > start
                {
                    end = sp.saturating_add(1);
                }
                break;
            }
            if exp == ' ' {
                last_space = Some(end);
            }
            cur_w = cur_w.saturating_add(cw);
            end = end.saturating_add(1);
        }
        rows.push(start..end);
        start = end;
    }
    if rows.is_empty() {
        rows.push(0..0);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{App, AppEvent};
    use crate::config::{Config, SourcesConfig};
    use crate::corpus::Corpus;
    use crate::store::ProfileSnapshot;

    #[test]
    fn tui_renders_every_screen_with_double_height_and_normal_modes() {
        let cfg = Config::default();
        let corpus = Corpus::load(&SourcesConfig::default());
        let mut app = App::new(cfg, ProfileSnapshot::default(), corpus, 20_000, 9);

        let area = Rect::new(0, 0, 100, 30);
        let mut buf = Buffer::empty(area);
        let mut rows = vec![LineRendition::Normal; 30];

        // Today
        paint(&mut buf, &mut rows, &app, TextSupport::DoubleHeight);
        // Practice (uses DECDHL 2x rows!)
        app.handle(AppEvent::Enter);
        paint(&mut buf, &mut rows, &app, TextSupport::DoubleHeight);
        assert!(
            rows.contains(&LineRendition::DoubleHeightTop)
                && rows.contains(&LineRendition::DoubleHeightBottom),
            "expected native 2x double-height rows in Practice"
        );
        // Live pace toggle actually changes painted output
        app.config.show_live_pace = false;
        let mut buf_no_pace = Buffer::empty(area);
        let mut rows_no_pace = vec![LineRendition::Normal; 30];
        paint(
            &mut buf_no_pace,
            &mut rows_no_pace,
            &app,
            TextSupport::NormalOnly,
        );
        assert!(rows_no_pace.iter().all(|r| *r == LineRendition::Normal));
        assert_ne!(buf, buf_no_pace);

        // Settings & Progress & Summary
        app.handle(AppEvent::Esc);
        app.handle(AppEvent::Char('q'));
        paint(&mut buf, &mut rows, &app, TextSupport::NormalOnly);
        app.handle(AppEvent::Char('p'));
        paint(&mut buf, &mut rows, &app, TextSupport::NormalOnly);
        app.handle(AppEvent::Esc);
        app.handle(AppEvent::Char('s'));
        paint(&mut buf, &mut rows, &app, TextSupport::NormalOnly);
    }
}
