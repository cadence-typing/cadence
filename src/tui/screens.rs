//! Wada Copper & Strop editorial TUI screens (Studies 01–05):
//! Today, Practice (2x native DECDHL canvas), Summary, Progress, Settings.

use std::ops::Range;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthChar;

use crate::app::{App, Screen, SessionState};
use crate::calculus::{Activity, SkillKind, error_posterior_bps};
use crate::config::TextSize;
use crate::ledger::{CorrectionMode, UnitSpan};

use super::native_text::{CELL_HEIGHT, CELL_WIDTH, NativeText};
use super::text_protocol::{LineRendition, TextSupport};
use super::theme::{Palette, SemanticRole as Role};

const SPARK_GLYPHS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Paint the entire terminal frame without mutating product state.
pub fn paint(buffer: &mut Buffer, rows: &mut [LineRendition], app: &App, support: TextSupport) {
    let area = buffer.area;
    let palette = Palette::for_theme(app.config.theme);
    fill_rect(
        buffer,
        area,
        Style::default()
            .bg(palette.color(Role::Background))
            .fg(palette.color(Role::Text)),
    );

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

    match app.screen {
        Screen::Practice => {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(5), Constraint::Length(1)])
                .split(area);
            let mut native = NativeText::new(support, chunks[0], area, rows);
            let used_large = paint_practice(buffer, chunks[0], app, palette, &mut native);
            paint_practice_modeline(buffer, chunks[1], app, palette, used_large);
        }
        Screen::Today | Screen::Summary | Screen::Progress | Screen::Settings => {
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
                Screen::Summary => paint_summary(buffer, chunks[1], app, palette),
                Screen::Progress => paint_progress(buffer, chunks[1], app, palette),
                Screen::Settings => paint_settings(buffer, chunks[1], app, palette),
                Screen::Practice => {}
            }
            paint_modeline(buffer, chunks[2], app, palette);
        }
    }
}

fn fill_rect(buffer: &mut Buffer, area: Rect, style: Style) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buffer.cell_mut((x, y)) {
                cell.set_char(' ').set_style(style);
            }
        }
    }
}

fn draw_hairline(buffer: &mut Buffer, x: u16, y: u16, width: u16, palette: Palette) {
    let style = Style::default()
        .bg(palette.color(Role::Background))
        .fg(palette.color(Role::Guide));
    for col in x..x.saturating_add(width) {
        if let Some(cell) = buffer.cell_mut((col, y)) {
            cell.set_char('─').set_style(style);
        }
    }
}

fn draw_vdivider(buffer: &mut Buffer, x: u16, y: u16, height: u16, palette: Palette) {
    let style = Style::default()
        .bg(palette.color(Role::Background))
        .fg(palette.color(Role::Guide));
    for row in y..y.saturating_add(height) {
        if let Some(cell) = buffer.cell_mut((x, row)) {
            cell.set_char('│').set_style(style);
        }
    }
}

fn editorial_rect(area: Rect, max_w: u16, max_h: u16) -> Rect {
    let w = area
        .width
        .saturating_sub(4)
        .min(max_w)
        .max(area.width.min(34));
    let h = area.height.saturating_sub(2).min(max_h).max(1);
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    Rect::new(x, y, w, h)
}

fn activity_role(activity: Activity) -> Role {
    match activity {
        Activity::Prose => Role::Focus,
        Activity::Chords => Role::Correct,
        Activity::Code => Role::Mist,
        Activity::Shell => Role::Olive,
        Activity::Symbols => Role::Warning,
        Activity::Numpad => Role::Focus,
    }
}

fn activity_short(activity: Activity) -> &'static str {
    match activity {
        Activity::Prose => "Prose",
        Activity::Chords => "Chords",
        Activity::Code => "Code",
        Activity::Shell => "Shell",
        Activity::Symbols => "Symbols",
        Activity::Numpad => "Numpad",
    }
}

fn paint_topbar(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let bar_style = Style::default()
        .bg(palette.color(Role::Panel))
        .fg(palette.color(Role::Muted));
    fill_rect(buffer, area, bar_style);

    let screen_title = match app.screen {
        Screen::Today => "Today",
        Screen::Practice => "Practice",
        Screen::Summary => "Session Complete",
        Screen::Progress => "Progress",
        Screen::Settings => "Settings",
    };

    let left_line = Line::from(vec![
        Span::styled(
            " CADENCE ",
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Focus))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "v2.1 ",
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Faint)),
        ),
        Span::styled(
            screen_title,
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Secondary)),
        ),
    ]);
    Paragraph::new(left_line).render(area, buffer);

    let due = app.profile.due_items(app.today, None).len();
    let local_total =
        app.corpus.local_code_count + app.corpus.local_prose_count + app.corpus.local_shell_count;
    let right_spans = match app.screen {
        Screen::Settings if app.status_notice.is_some() => vec![Span::styled(
            "● saved to ~/.config/cadence/v2.toml ",
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Correct)),
        )],
        Screen::Summary => vec![Span::styled(
            "saved to v2.sqlite ",
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Correct)),
        )],
        Screen::Today | Screen::Practice | Screen::Progress | Screen::Settings => {
            let mut spans = vec![Span::styled(
                format!("{} sessions", app.profile.session_count),
                bar_style,
            )];
            if due > 0 {
                spans.push(Span::styled(" · ", bar_style));
                spans.push(Span::styled(
                    format!("{due} due SRS"),
                    Style::default()
                        .bg(palette.color(Role::Panel))
                        .fg(palette.color(Role::Warning)),
                ));
            }
            if local_total > 0 {
                spans.push(Span::styled(" · ", bar_style));
                spans.push(Span::styled(
                    format!("{local_total} local chunks"),
                    Style::default()
                        .bg(palette.color(Role::Panel))
                        .fg(palette.color(Role::Correct)),
                ));
            }
            spans.push(Span::styled(" ", bar_style));
            spans
        }
    };
    let right_w: usize = right_spans.iter().map(|s| s.content.chars().count()).sum();
    let rw = u16::try_from(right_w).unwrap_or(0);
    if area.width > rw.saturating_add(24) {
        let rx = area.right().saturating_sub(rw);
        Paragraph::new(Line::from(right_spans)).render(Rect::new(rx, area.y, rw, 1), buffer);
    }
}

fn paint_modeline(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let bar_style = Style::default()
        .bg(palette.color(Role::Panel))
        .fg(palette.color(Role::Muted));
    fill_rect(buffer, area, bar_style);

    let (badge, badge_role, mid_spans, right_text) = match app.screen {
        Screen::Today => (
            " TODAY ",
            Role::Focus,
            vec![
                Span::styled(
                    " 1–6 solo ",
                    Style::default()
                        .bg(palette.color(Role::Panel))
                        .fg(palette.color(Role::Secondary)),
                ),
                Span::styled(
                    " p progress ",
                    Style::default()
                        .bg(palette.color(Role::Raised))
                        .fg(palette.color(Role::Secondary)),
                ),
                Span::styled(" ", bar_style),
                Span::styled(
                    " s settings ",
                    Style::default()
                        .bg(palette.color(Role::Raised))
                        .fg(palette.color(Role::Secondary)),
                ),
            ],
            "q quit ",
        ),
        Screen::Summary => (
            " DONE ",
            Role::Correct,
            vec![
                Span::styled(
                    " Enter Today ",
                    Style::default()
                        .bg(palette.color(Role::Panel))
                        .fg(palette.color(Role::Secondary)),
                ),
                Span::styled(
                    " p progress ",
                    Style::default()
                        .bg(palette.color(Role::Raised))
                        .fg(palette.color(Role::Secondary)),
                ),
            ],
            "q quit ",
        ),
        Screen::Progress => (
            " PROGRESS ",
            Role::Focus,
            vec![Span::styled(
                " Enter / Esc Today",
                Style::default()
                    .bg(palette.color(Role::Panel))
                    .fg(palette.color(Role::Secondary)),
            )],
            "Law II Beta(1,19) · Law IV deficit ",
        ),
        Screen::Settings => (
            " SETTINGS ",
            Role::Focus,
            vec![Span::styled(
                " j/k move · h/l change · Esc Today",
                Style::default()
                    .bg(palette.color(Role::Panel))
                    .fg(palette.color(Role::Secondary)),
            )],
            "100% wired ",
        ),
        Screen::Practice => (" TYPE ", Role::Focus, Vec::new(), ""),
    };

    let mut left = vec![Span::styled(
        badge,
        Style::default()
            .bg(palette.color(badge_role))
            .fg(palette.color(Role::OnFocus))
            .add_modifier(Modifier::BOLD),
    )];
    left.extend(mid_spans);
    Paragraph::new(Line::from(left)).render(area, buffer);

    let rw = u16::try_from(right_text.chars().count()).unwrap_or(0);
    if area.width > rw.saturating_add(36) {
        let rx = area.right().saturating_sub(rw);
        buffer.set_stringn(
            rx,
            area.y,
            right_text,
            usize::from(rw),
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Faint)),
        );
    }
}

fn paint_practice_modeline(
    buffer: &mut Buffer,
    area: Rect,
    app: &App,
    palette: Palette,
    used_large: bool,
) {
    let bar_style = Style::default()
        .bg(palette.color(Role::Panel))
        .fg(palette.color(Role::Muted));
    fill_rect(buffer, area, bar_style);

    let Some(sess) = app.session.as_ref() else {
        return;
    };
    let (badge, badge_role) = if sess.paused {
        (" PAUSED ", Role::Warning)
    } else {
        let act = sess
            .phases
            .get(sess.phase_idx)
            .map_or(Activity::Prose, |p| p.activity);
        match act {
            Activity::Prose => (" PROSE ", Role::Focus),
            Activity::Chords => (" CHORDS ", Role::Correct),
            Activity::Code => (" CODE ", Role::Mist),
            Activity::Shell => (" SHELL ", Role::Olive),
            Activity::Symbols => (" SYMBOLS ", Role::Warning),
            Activity::Numpad => (" NUMPAD ", Role::Focus),
        }
    };

    let mut left = vec![
        Span::styled(
            badge,
            Style::default()
                .bg(palette.color(badge_role))
                .fg(palette.color(Role::OnFocus))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" ", bar_style),
    ];

    if sess.paused {
        left.push(Span::styled(
            "Enter/Esc resume · n next phase · q finish",
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Secondary)),
        ));
    } else {
        left.push(Span::styled(
            format!(" {} ", sess.prompt.focus_hint),
            Style::default()
                .bg(palette.color(Role::Raised))
                .fg(palette.color(Role::Secondary)),
        ));
        left.push(Span::styled(
            "  Esc pause · ^W word · Tab indent",
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Faint)),
        ));
    }
    Paragraph::new(Line::from(left)).render(area, buffer);

    let right = if used_large {
        "2× DECDHL "
    } else {
        "1× NORMAL "
    };
    let rw = u16::try_from(right.chars().count()).unwrap_or(0);
    if area.width > rw.saturating_add(44) {
        let rx = area.right().saturating_sub(rw);
        buffer.set_stringn(
            rx,
            area.y,
            right,
            usize::from(rw),
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Faint)),
        );
    }
}

// ============================================================================
// Study 01: Borderless Editorial Today + Law IV Proportional Color Ribbon
// ============================================================================

fn paint_today(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let rect = editorial_rect(area, 92, 18);
    let mut y = rect.y;

    // Header row: title + goal/mode + rotated-out next-day activity
    let title = format!("Today's {}-minute schedule", app.config.daily_minutes);
    buffer.set_stringn(
        rect.x,
        y,
        &title,
        usize::from(rect.width),
        Style::default()
            .bg(palette.color(Role::Background))
            .fg(palette.color(Role::Text))
            .add_modifier(Modifier::BOLD),
    );

    let rotated_out = app
        .config
        .activities
        .iter()
        .copied()
        .find(|a| !app.planned_phases.iter().any(|(p, _)| p == a));
    let mode_s = match app.config.correction_mode {
        CorrectionMode::Required => "required",
        CorrectionMode::Flow => "flow",
    };
    let meta = match rotated_out {
        Some(next) => format!(
            "goal {}% · {} · {} queued tomorrow",
            app.config.accuracy_target_pct,
            mode_s,
            activity_short(next)
        ),
        None => format!("goal {}% · {} mode", app.config.accuracy_target_pct, mode_s),
    };
    let mw = u16::try_from(meta.chars().count()).unwrap_or(0);
    if rect.width > mw.saturating_add(28) {
        buffer.set_stringn(
            rect.right().saturating_sub(mw),
            y,
            &meta,
            usize::from(mw),
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Muted)),
        );
    }
    y = y.saturating_add(2);

    // Proportional Law IV color ribbon (bar row + label row + duration row)
    if y.saturating_add(3) < rect.bottom() && !app.planned_phases.is_empty() {
        paint_law4_ribbon(
            buffer,
            Rect::new(rect.x, y, rect.width, 3),
            &app.planned_phases,
            palette,
        );
        y = y.saturating_add(4);
    }

    // Clean schedule rows with Strop left selection rail on row 0
    for (idx, &(activity, sec)) in app.planned_phases.iter().enumerate() {
        if y >= rect.bottom().saturating_sub(3) {
            break;
        }
        let is_first = idx == 0;
        let row_bg = if is_first {
            palette.color(Role::SelectedBackground)
        } else {
            palette.color(Role::Background)
        };
        fill_rect(
            buffer,
            Rect::new(rect.x, y, rect.width, 1),
            Style::default().bg(row_bg),
        );
        if is_first && let Some(cell) = buffer.cell_mut((rect.x, y)) {
            cell.set_char('▎')
                .set_style(Style::default().bg(row_bg).fg(palette.color(Role::Focus)));
        }

        let due_for_act = app.profile.due_items(app.today, Some(activity)).len();
        let subtitle = if due_for_act > 0 {
            format!(" · {due_for_act} due")
        } else if activity == Activity::Code && app.corpus.local_code_count > 0 {
            format!(" · +{} local", app.corpus.local_code_count)
        } else {
            String::new()
        };

        let left = Line::from(vec![
            Span::styled(
                format!(" {} ", activity.id() + 1),
                Style::default()
                    .bg(row_bg)
                    .fg(palette.color(if is_first { Role::Focus } else { Role::Faint }))
                    .add_modifier(if is_first {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ),
            Span::styled(
                activity.label(),
                Style::default()
                    .bg(row_bg)
                    .fg(palette.color(if is_first {
                        Role::Text
                    } else {
                        Role::Secondary
                    }))
                    .add_modifier(if is_first {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ),
            Span::styled(
                subtitle,
                Style::default()
                    .bg(row_bg)
                    .fg(palette.color(if due_for_act > 0 {
                        Role::Warning
                    } else {
                        Role::Faint
                    })),
            ),
        ]);
        Paragraph::new(left).render(
            Rect::new(rect.x.saturating_add(1), y, rect.width.saturating_sub(1), 1),
            buffer,
        );

        let pace = app
            .profile
            .pace_targets
            .get(&activity)
            .map_or_else(|| "calibrating".to_string(), |w| format!("goal {w} wpm"));
        let dur = format!("{}m {:02}s", sec / 60, sec % 60);
        let right = Line::from(vec![
            Span::styled(
                format!("{pace}   "),
                Style::default().bg(row_bg).fg(palette.color(Role::Muted)),
            ),
            Span::styled(
                format!("{dur} "),
                Style::default().bg(row_bg).fg(palette.color(if is_first {
                    Role::Correct
                } else {
                    Role::Secondary
                })),
            ),
        ]);
        let rw = u16::try_from(pace.len() + 3 + dur.len() + 1).unwrap_or(0);
        if rect.width > rw.saturating_add(30) {
            Paragraph::new(right)
                .render(Rect::new(rect.right().saturating_sub(rw), y, rw, 1), buffer);
        }
        y = y.saturating_add(1);
    }

    // Hairline + weakest skill pills + copper primary CTA
    y = y.saturating_add(1);
    if y.saturating_add(1) < rect.bottom() {
        draw_hairline(buffer, rect.x, y, rect.width, palette);
        y = y.saturating_add(1);
    }
    if y < rect.bottom() {
        let weak = app.profile.weakest_skills(4);
        let mut left_spans = vec![Span::styled(
            "WEAKEST SKILLS  ",
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Muted)),
        )];
        if weak.is_empty() {
            left_spans.push(Span::styled(
                " cold start (Law II exploration active) ",
                Style::default()
                    .bg(palette.color(Role::Raised))
                    .fg(palette.color(Role::Muted)),
            ));
        } else {
            for (idx, (rec, _)) in weak.iter().enumerate() {
                let err_pct = error_posterior_bps(rec.attempts, rec.misses) / 100;
                let key_role = match idx {
                    0 => Role::Error,
                    1 => Role::Warning,
                    2 => Role::Focus,
                    _ => Role::Secondary,
                };
                left_spans.push(Span::styled(
                    format!(" {} ", rec.key),
                    Style::default()
                        .bg(palette.color(Role::Raised))
                        .fg(palette.color(key_role))
                        .add_modifier(Modifier::BOLD),
                ));
                left_spans.push(Span::styled(
                    format!("{err_pct}% "),
                    Style::default()
                        .bg(palette.color(Role::Raised))
                        .fg(palette.color(Role::Muted)),
                ));
                left_spans.push(Span::styled(
                    " ",
                    Style::default().bg(palette.color(Role::Background)),
                ));
            }
        }
        Paragraph::new(Line::from(left_spans)).render(Rect::new(rect.x, y, rect.width, 1), buffer);

        let cta = format!(" Enter · Begin {}m session ", app.config.daily_minutes);
        let cw = u16::try_from(cta.chars().count()).unwrap_or(0);
        if rect.width > cw.saturating_add(12) {
            buffer.set_stringn(
                rect.right().saturating_sub(cw),
                y,
                &cta,
                usize::from(cw),
                Style::default()
                    .bg(palette.color(Role::Focus))
                    .fg(palette.color(Role::OnFocus))
                    .add_modifier(Modifier::BOLD),
            );
        }
    }
}

fn paint_law4_ribbon(
    buffer: &mut Buffer,
    area: Rect,
    phases: &[(Activity, u64)],
    palette: Palette,
) {
    let total_sec: u64 = phases.iter().map(|(_, s)| *s).sum::<u64>().max(1);
    let gaps = u16::try_from(phases.len().saturating_sub(1)).unwrap_or(0);
    let usable_w = area.width.saturating_sub(gaps);
    let mut x = area.x;

    for (idx, &(activity, sec)) in phases.iter().enumerate() {
        let seg_w = if idx + 1 == phases.len() {
            area.right().saturating_sub(x)
        } else {
            let scaled = u64::from(usable_w).saturating_mul(sec) / total_sec;
            u16::try_from(scaled).unwrap_or(1).max(1)
        };
        let role = activity_role(activity);
        let bar_style = Style::default()
            .bg(palette.color(Role::Background))
            .fg(palette.color(role));
        for col in x..x.saturating_add(seg_w).min(area.right()) {
            if let Some(cell) = buffer.cell_mut((col, area.y)) {
                cell.set_char('▀').set_style(bar_style);
            }
        }
        if area.height >= 2 {
            buffer.set_stringn(
                x,
                area.y.saturating_add(1),
                activity_short(activity),
                usize::from(seg_w),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(role))
                    .add_modifier(Modifier::BOLD),
            );
        }
        if area.height >= 3 {
            let dur = format!("{}m {:02}s", sec / 60, sec % 60);
            buffer.set_stringn(
                x,
                area.y.saturating_add(2),
                &dur,
                usize::from(seg_w),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Muted)),
            );
        }
        x = x.saturating_add(seg_w).saturating_add(1);
        if x >= area.right() {
            break;
        }
    }
}

// ============================================================================
// Study 02: Quiet Route Line, Thin Progress Rail & 2x DECDHL Canvas
// ============================================================================

fn paint_practice(
    buffer: &mut Buffer,
    area: Rect,
    app: &App,
    palette: Palette,
    native: &mut NativeText<'_>,
) -> bool {
    let Some(sess) = app.session.as_ref() else {
        return false;
    };
    let Some(phase) = sess.phases.get(sess.phase_idx) else {
        return false;
    };

    if sess.paused {
        let card = editorial_rect(area, 62, 7);
        fill_rect(
            buffer,
            card,
            Style::default()
                .bg(palette.color(Role::Panel))
                .fg(palette.color(Role::Text)),
        );
        for col in card.left()..card.right() {
            if let Some(cell) = buffer.cell_mut((col, card.y)) {
                cell.set_char('▀').set_style(
                    Style::default()
                        .bg(palette.color(Role::Panel))
                        .fg(palette.color(Role::Warning)),
                );
            }
        }
        let lines = vec![
            Line::from(""),
            Line::from(Span::styled(
                "  PRACTICE PAUSED · CLOCK STOPPED",
                Style::default()
                    .bg(palette.color(Role::Panel))
                    .fg(palette.color(Role::Warning))
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "  Prompt hidden so pause time is never free reading time.",
                Style::default()
                    .bg(palette.color(Role::Panel))
                    .fg(palette.color(Role::Secondary)),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "  Enter / Esc resume   ·   n next phase   ·   q finish",
                Style::default()
                    .bg(palette.color(Role::Panel))
                    .fg(palette.color(Role::Muted)),
            )),
        ];
        Paragraph::new(lines).render(card, buffer);
        return false;
    }

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(4),
            Constraint::Length(1),
        ])
        .split(area);

    paint_route_line(buffer, layout[0], app, sess, phase.activity, palette);
    paint_progress_rail(
        buffer,
        layout[1],
        phase.elapsed_us,
        phase.target_sec,
        palette,
    );
    let spans = sess.ledger.spans();
    let used_large = paint_canvas(
        buffer,
        layout[2],
        &spans,
        app.config.text_size,
        palette,
        native,
    );
    paint_practice_subhint(buffer, layout[3], sess, &spans, palette);
    used_large
}

fn paint_route_line(
    buffer: &mut Buffer,
    area: Rect,
    app: &App,
    sess: &SessionState,
    activity: Activity,
    palette: Palette,
) {
    let mut left_spans = vec![Span::styled(
        "  ",
        Style::default().bg(palette.color(Role::Background)),
    )];
    for (i, p) in sess.phases.iter().enumerate() {
        let name = activity_short(p.activity).to_ascii_lowercase();
        if i < sess.phase_idx {
            left_spans.push(Span::styled(
                "✓ ",
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Correct)),
            ));
            left_spans.push(Span::styled(
                format!("{name}  "),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Faint)),
            ));
        } else if i == sess.phase_idx {
            left_spans.push(Span::styled(
                format!("● {name}  "),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Focus))
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            left_spans.push(Span::styled(
                format!("○ {name}  "),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Faint)),
            ));
        }
    }
    Paragraph::new(Line::from(left_spans)).render(area, buffer);

    let Some(phase) = sess.phases.get(sess.phase_idx) else {
        return;
    };
    let elapsed_sec = phase.elapsed_us / 1_000_000;
    let rem_sec = phase.target_sec.saturating_sub(elapsed_sec);
    let time_str = format!("{}:{:02}  ", rem_sec / 60, rem_sec % 60);

    let right_spans = if app.config.show_live_pace {
        let combined = phase.summary.combine(sess.ledger.summary());
        let wpm = combined.net_wpm_x10();
        let acc = combined.accuracy_bps();
        let goal_bps = u64::from(app.config.accuracy_target_pct.get()) * 100;
        let acc_role = if acc >= goal_bps {
            Role::Secondary
        } else {
            Role::Warning
        };
        let mut s = vec![Span::styled(
            format!("{}.{} wpm", wpm / 10, wpm % 10),
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Correct)),
        )];
        if let Some(goal) = app.profile.pace_targets.get(&activity) {
            s.push(Span::styled(
                format!(" / {goal}"),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Faint)),
            ));
        }
        s.push(Span::styled(
            " · ",
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Faint)),
        ));
        s.push(Span::styled(
            format!("{}.{}%", acc / 100, (acc % 100) / 10),
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(acc_role)),
        ));
        s.push(Span::styled(
            format!(" · {time_str}"),
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Faint)),
        ));
        s
    } else {
        vec![Span::styled(
            time_str,
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Faint)),
        )]
    };
    let rw = u16::try_from(
        right_spans
            .iter()
            .map(|s| s.content.chars().count())
            .sum::<usize>(),
    )
    .unwrap_or(0);
    if area.width > rw.saturating_add(24) {
        let rx = area.right().saturating_sub(rw);
        Paragraph::new(Line::from(right_spans)).render(Rect::new(rx, area.y, rw, 1), buffer);
    }
}

fn paint_progress_rail(
    buffer: &mut Buffer,
    area: Rect,
    elapsed_us: u64,
    target_sec: u64,
    palette: Palette,
) {
    let inset = 2u16;
    let width = area.width.saturating_sub(inset.saturating_mul(2));
    if width == 0 {
        return;
    }
    let total_us = target_sec.saturating_mul(1_000_000).max(1);
    let filled = u16::try_from(
        u128::from(width).saturating_mul(u128::from(elapsed_us.min(total_us)))
            / u128::from(total_us),
    )
    .unwrap_or(0)
    .min(width);

    let done_style = Style::default()
        .bg(palette.color(Role::Background))
        .fg(palette.color(Role::Focus));
    let rem_style = Style::default()
        .bg(palette.color(Role::Background))
        .fg(palette.color(Role::Guide));

    for i in 0..width {
        let x = area.x.saturating_add(inset).saturating_add(i);
        if let Some(cell) = buffer.cell_mut((x, area.y)) {
            if i < filled {
                cell.set_char('━').set_style(done_style);
            } else {
                cell.set_char('─').set_style(rem_style);
            }
        }
    }
}

fn paint_canvas(
    buffer: &mut Buffer,
    canvas: Rect,
    spans: &[UnitSpan],
    preferred: TextSize,
    palette: Palette,
    native: &mut NativeText<'_>,
) -> bool {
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
                    .map(|s| char_w(display_char(*s, 0)))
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
    use_large
}

fn paint_span_row(
    buffer: &mut Buffer,
    row: Rect,
    spans: &[UnitSpan],
    is_code: bool,
    widest: usize,
    palette: Palette,
) {
    let row_w: usize = spans
        .iter()
        .enumerate()
        .map(|(col, s)| char_w(display_char(*s, col)))
        .sum();
    let target_w = if is_code { widest } else { row_w };
    let inset = usize::from(row.width).saturating_sub(target_w) / 2;
    let mut x = row.x.saturating_add(u16::try_from(inset).unwrap_or(0));

    for (col_idx, &span) in spans.iter().enumerate() {
        if x >= row.right() {
            break;
        }
        let ch = display_char(span, col_idx);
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
                .fg(palette.color(Role::OnFocus))
                .add_modifier(Modifier::BOLD),
            UnitSpan::Pending { expected } => Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(if expected == '\n' {
                    Role::Faint
                } else {
                    Role::Text
                })),
            UnitSpan::AutoIndent { .. } => Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Guide)),
        };
        if let Some(cell) = buffer.cell_mut((x, row.y)) {
            cell.set_char(ch).set_style(style);
        }
        x = x.saturating_add(u16::try_from(char_w(ch)).unwrap_or(1));
    }
}

fn paint_practice_subhint(
    buffer: &mut Buffer,
    area: Rect,
    sess: &SessionState,
    spans: &[UnitSpan],
    palette: Palette,
) {
    let (msg, role) = if let Some(UnitSpan::Wrong { expected, typed }) = spans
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
        (
            format!("Expected {exp_s} (typed '{typed}') — type {exp_s} to continue"),
            Role::Error,
        )
    } else if sess.ledger.ready_for_submit() {
        (
            "Entry complete — press Enter to submit".to_string(),
            Role::Correct,
        )
    } else if sess.prompt.activity.uses_auto_indent() {
        (
            format!(
                "auto-indent neutral (Law I)  ·  source: {}",
                sess.prompt.source_label
            ),
            Role::Faint,
        )
    } else {
        (format!("source: {}", sess.prompt.source_label), Role::Faint)
    };

    let mw = u16::try_from(msg.chars().count()).unwrap_or(0);
    let x = area.x + area.width.saturating_sub(mw) / 2;
    buffer.set_stringn(
        x,
        area.y,
        &msg,
        usize::from(area.width),
        Style::default()
            .bg(palette.color(Role::Background))
            .fg(palette.color(role)),
    );
}

// ============================================================================
// Study 03: Hero Stat Strip, Accuracy Block Bars & Pace Deltas (Summary)
// ============================================================================

fn paint_summary(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let rect = editorial_rect(area, 90, 18);
    let Some(sum) = app.last_summary.as_ref() else {
        buffer.set_stringn(
            rect.x,
            rect.y,
            "No session completed yet.",
            usize::from(rect.width),
            Style::default().fg(palette.color(Role::Muted)),
        );
        return;
    };

    // 3 top-ruled stat cards
    let card_h = 4u16;
    if rect.height >= card_h {
        let cards = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Ratio(1, 3),
                Constraint::Ratio(1, 3),
                Constraint::Ratio(1, 3),
            ])
            .split(Rect::new(rect.x, rect.y, rect.width, card_h));

        let wpm = sum.total.net_wpm_x10();
        let acc = sum.total.accuracy_bps();
        paint_stat_card(
            buffer,
            shrink_right(cards[0], 2),
            "NET SPEED",
            &format!("{}.{} wpm", wpm / 10, wpm % 10),
            Role::Focus,
            palette,
        );
        paint_stat_card(
            buffer,
            shrink_right(cards[1], 2),
            "FIRST-PASS ACCURACY",
            &format!("{}.{:02}%", acc / 100, acc % 100),
            Role::Correct,
            palette,
        );
        paint_stat_card(
            buffer,
            cards[2],
            "ACTIVE TIME",
            &format!("{}m {:02}s", sum.duration_sec / 60, sum.duration_sec % 60),
            Role::Guide,
            palette,
        );
    }

    let mut y = rect.y.saturating_add(5);
    for &(act, _sec, s, prev_pace, next_pace) in &sum.per_activity {
        if y >= rect.bottom().saturating_sub(2) {
            break;
        }
        let aw = s.net_wpm_x10();
        let aa = s.accuracy_bps();
        let bar = block_bar(aa, 10_000, 10);
        let bar_role = if aa >= u64::from(app.config.accuracy_target_pct.get()) * 100 {
            activity_role(act)
        } else if aa >= 9_500 {
            Role::Warning
        } else {
            Role::Error
        };
        let (delta_str, delta_role) = if next_pace == 0 {
            ("calibrating".to_string(), Role::Muted)
        } else if prev_pace == 0 || next_pace > prev_pace {
            (format!("↑ {next_pace} wpm"), Role::Correct)
        } else if next_pace < prev_pace {
            (format!("↓ {next_pace} wpm"), Role::Warning)
        } else {
            (format!("= {next_pace} wpm"), Role::Muted)
        };

        let line = Line::from(vec![
            Span::styled(
                format!("{:<22}", act.label()),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Secondary)),
            ),
            Span::styled(
                format!("{bar}   "),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(bar_role)),
            ),
            Span::styled(
                format!("{:>3}.{} wpm   ", aw / 10, aw % 10),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Text)),
            ),
            Span::styled(
                format!("{:>3}.{}%   ", aa / 100, (aa % 100) / 10),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(
                        if aa >= u64::from(app.config.accuracy_target_pct.get()) * 100 {
                            Role::Correct
                        } else {
                            Role::Warning
                        },
                    )),
            ),
            Span::styled(
                delta_str,
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(delta_role)),
            ),
        ]);
        Paragraph::new(line).render(Rect::new(rect.x, y, rect.width, 1), buffer);
        y = y.saturating_add(1);
    }

    if !sum.missed_words.is_empty() && y.saturating_add(2) < rect.bottom() {
        y = y.saturating_add(1);
        draw_hairline(buffer, rect.x, y, rect.width, palette);
        y = y.saturating_add(1);
        let mut chips = vec![Span::styled(
            "SRS QUEUED FOR TOMORROW  ",
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Muted)),
        )];
        for word in sum.missed_words.iter().take(6) {
            chips.push(Span::styled(
                format!(" {word} "),
                Style::default()
                    .bg(palette.color(Role::Raised))
                    .fg(palette.color(Role::Warning)),
            ));
            chips.push(Span::styled(
                " ",
                Style::default().bg(palette.color(Role::Background)),
            ));
        }
        Paragraph::new(Line::from(chips)).render(Rect::new(rect.x, y, rect.width, 1), buffer);
    }
}

fn paint_stat_card(
    buffer: &mut Buffer,
    area: Rect,
    label: &str,
    value: &str,
    accent: Role,
    palette: Palette,
) {
    if area.width < 6 || area.height < 3 {
        return;
    }
    let panel_bg = palette.color(Role::Panel);
    fill_rect(buffer, area, Style::default().bg(panel_bg));
    for col in area.left()..area.right() {
        if let Some(cell) = buffer.cell_mut((col, area.y)) {
            cell.set_char('▀')
                .set_style(Style::default().bg(panel_bg).fg(palette.color(accent)));
        }
    }
    buffer.set_stringn(
        area.x.saturating_add(2),
        area.y.saturating_add(1),
        label,
        usize::from(area.width.saturating_sub(3)),
        Style::default().bg(panel_bg).fg(palette.color(Role::Muted)),
    );
    let val_role = if accent == Role::Guide {
        Role::Secondary
    } else {
        accent
    };
    buffer.set_stringn(
        area.x.saturating_add(2),
        area.y.saturating_add(2),
        value,
        usize::from(area.width.saturating_sub(3)),
        Style::default()
            .bg(panel_bg)
            .fg(palette.color(val_role))
            .add_modifier(Modifier::BOLD),
    );
}

fn shrink_right(r: Rect, px: u16) -> Rect {
    Rect::new(r.x, r.y, r.width.saturating_sub(px), r.height)
}

// ============================================================================
// Study 04: Split Hairline Progress Grid (Sparklines + Skill Heat Bars)
// ============================================================================

fn paint_progress(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let rect = editorial_rect(area, 94, 16);
    let wide = rect.width >= 78;

    let (left_area, right_area) = if wide {
        let split_x = rect.x + (rect.width * 53) / 100;
        draw_vdivider(buffer, split_x, rect.y, rect.height, palette);
        (
            Rect::new(
                rect.x,
                rect.y,
                split_x.saturating_sub(rect.x).saturating_sub(2),
                rect.height,
            ),
            Rect::new(
                split_x.saturating_add(3),
                rect.y,
                rect.right().saturating_sub(split_x.saturating_add(3)),
                rect.height,
            ),
        )
    } else {
        let mid = rect.height / 2;
        (
            Rect::new(rect.x, rect.y, rect.width, mid),
            Rect::new(
                rect.x,
                rect.y + mid,
                rect.width,
                rect.height.saturating_sub(mid),
            ),
        )
    };

    // Left column: Activity Trends (7-session sparklines) + Law VI goal + Law IV balance meter
    buffer.set_stringn(
        left_area.x,
        left_area.y,
        "ACTIVITY TRENDS (LAST 7) · GOAL · BALANCE",
        usize::from(left_area.width),
        Style::default()
            .bg(palette.color(Role::Background))
            .fg(palette.color(Role::Muted)),
    );

    for (idx, a) in Activity::ALL.iter().enumerate() {
        let y = left_area
            .y
            .saturating_add(2)
            .saturating_add(u16::try_from(idx).unwrap_or(0));
        if y >= left_area.bottom() {
            break;
        }
        let spark = activity_sparkline(app, *a);
        let pace = app
            .profile
            .pace_targets
            .get(a)
            .map_or_else(|| "   —  ".to_string(), |w| format!("{w:>2} wpm"));
        let def_sec = app.profile.deficits.get(a).copied().unwrap_or(0) / 10_000;
        let (meter, meter_role) = deficit_meter(def_sec);
        let def_note = if def_sec > 15 {
            format!(" +{def_sec}s")
        } else {
            String::new()
        };

        let line = Line::from(vec![
            Span::styled(
                format!("{:<9}", activity_short(*a)),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Secondary)),
            ),
            Span::styled(
                format!("{spark}  "),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(activity_role(*a))),
            ),
            Span::styled(
                format!("{pace}  "),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(Role::Text))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{meter}{def_note}"),
                Style::default()
                    .bg(palette.color(Role::Background))
                    .fg(palette.color(meter_role)),
            ),
        ]);
        Paragraph::new(line).render(Rect::new(left_area.x, y, left_area.width, 1), buffer);
    }

    // Right column: Weakest Unified Skills (Law II Beta Posterior + Heat Bars)
    buffer.set_stringn(
        right_area.x,
        right_area.y,
        "WEAKEST UNIFIED SKILLS (LAW II)",
        usize::from(right_area.width),
        Style::default()
            .bg(palette.color(Role::Background))
            .fg(palette.color(Role::Muted)),
    );

    let weak = app.profile.weakest_skills(8);
    if weak.is_empty() {
        buffer.set_stringn(
            right_area.x,
            right_area.y.saturating_add(2),
            "Complete a session to build your unified heatmap.",
            usize::from(right_area.width),
            Style::default()
                .bg(palette.color(Role::Background))
                .fg(palette.color(Role::Faint)),
        );
    } else {
        for (idx, (rec, _prio)) in weak.iter().enumerate() {
            let y = right_area
                .y
                .saturating_add(2)
                .saturating_add(u16::try_from(idx).unwrap_or(0));
            if y >= right_area.bottom() {
                break;
            }
            let err_bps = error_posterior_bps(rec.attempts, rec.misses);
            let heat = block_bar(err_bps.min(2_500), 2_500, 6);
            let heat_role = if err_bps >= 1_200 {
                Role::Error
            } else if err_bps >= 800 {
                Role::Warning
            } else if err_bps >= 550 {
                Role::Focus
            } else {
                Role::Correct
            };
            let (tag, tag_role) = match rec.kind {
                SkillKind::Transition => ("TR", Role::Mist),
                SkillKind::Chord => ("CH", Role::Focus),
                SkillKind::Lexeme => ("LX", Role::Olive),
            };
            let line = Line::from(vec![
                Span::styled(
                    format!(" {tag} "),
                    Style::default()
                        .bg(palette.color(Role::Raised))
                        .fg(palette.color(tag_role)),
                ),
                Span::styled(
                    format!(" {:<4} ", rec.key),
                    Style::default()
                        .bg(palette.color(Role::Background))
                        .fg(palette.color(Role::Text))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{heat}  "),
                    Style::default()
                        .bg(palette.color(Role::Background))
                        .fg(palette.color(heat_role)),
                ),
                Span::styled(
                    format!("{:>2}.{}%  ", err_bps / 100, (err_bps % 100) / 10),
                    Style::default()
                        .bg(palette.color(Role::Background))
                        .fg(palette.color(heat_role)),
                ),
                Span::styled(
                    format!("{}ms", rec.mean_iki_us / 1000),
                    Style::default()
                        .bg(palette.color(Role::Background))
                        .fg(palette.color(Role::Faint)),
                ),
            ]);
            Paragraph::new(line).render(Rect::new(right_area.x, y, right_area.width, 1), buffer);
        }
    }
}

fn activity_sparkline(app: &App, activity: Activity) -> String {
    let mut vals: Vec<u64> = app
        .profile
        .recent_sessions
        .iter()
        .filter_map(|s| s.per_activity_wpm_x10.get(&activity).copied())
        .take(7)
        .collect();
    vals.reverse();
    if vals.is_empty() {
        return "·······".to_string();
    }
    let min_v = vals.iter().copied().min().unwrap_or(0);
    let max_v = vals.iter().copied().max().unwrap_or(1);
    let span = max_v.saturating_sub(min_v);
    let pad = 7usize.saturating_sub(vals.len());
    let mut out = String::with_capacity(21);
    for _ in 0..pad {
        out.push('·');
    }
    for v in vals {
        let bucket = (v.saturating_sub(min_v))
            .saturating_mul(7)
            .checked_div(span)
            .map_or(3usize, |q| usize::try_from(q).unwrap_or(0));
        out.push(SPARK_GLYPHS[bucket.min(7)]);
    }
    out
}

fn deficit_meter(def_sec: i64) -> (&'static str, Role) {
    if def_sec <= -20 {
        ("●────", Role::Faint)
    } else if def_sec < -5 {
        ("─●───", Role::Faint)
    } else if def_sec <= 5 {
        ("──●──", Role::Mist)
    } else if def_sec <= 20 {
        ("───●─", Role::Focus)
    } else {
        ("────●", Role::Focus)
    }
}

// ============================================================================
// Study 05: Strop Selection Rail + Live Swatch Preview (Settings)
// ============================================================================

fn paint_settings(buffer: &mut Buffer, area: Rect, app: &App, palette: Palette) {
    let rect = editorial_rect(area, 92, 14);
    let wide = rect.width >= 76;

    let (left_area, right_area) = if wide {
        let split_x = rect.x + rect.width / 2;
        draw_vdivider(buffer, split_x, rect.y, rect.height, palette);
        (
            Rect::new(
                rect.x,
                rect.y,
                split_x.saturating_sub(rect.x).saturating_sub(2),
                rect.height,
            ),
            Rect::new(
                split_x.saturating_add(3),
                rect.y,
                rect.right().saturating_sub(split_x.saturating_add(3)),
                rect.height,
            ),
        )
    } else {
        let mid = 8u16.min(rect.height / 2);
        (
            Rect::new(rect.x, rect.y, rect.width, mid),
            Rect::new(
                rect.x,
                rect.y + mid,
                rect.width,
                rect.height.saturating_sub(mid),
            ),
        )
    };

    // Left: Practice & Display (rows 0..6)
    buffer.set_stringn(
        left_area.x,
        left_area.y,
        "PRACTICE & DISPLAY",
        usize::from(left_area.width),
        Style::default()
            .bg(palette.color(Role::Background))
            .fg(palette.color(Role::Muted)),
    );

    let scalar_rows: [(&str, String, Role); 6] = [
        (
            "Daily duration",
            format!("{} min", app.config.daily_minutes),
            Role::Text,
        ),
        (
            "Accuracy target",
            format!("{}%", app.config.accuracy_target_pct),
            Role::Text,
        ),
        (
            "Correction mode",
            match app.config.correction_mode {
                CorrectionMode::Required => "required".into(),
                CorrectionMode::Flow => "flow".into(),
            },
            Role::Secondary,
        ),
        ("Theme", app.config.theme.short_name().into(), Role::Focus),
        (
            "Text size",
            match app.config.text_size {
                TextSize::Auto => "auto (2×)".into(),
                TextSize::Large => "large (2×)".into(),
                TextSize::Normal => "normal (1×)".into(),
            },
            Role::Secondary,
        ),
        (
            "Live pace",
            if app.config.show_live_pace {
                "on"
            } else {
                "off"
            }
            .into(),
            if app.config.show_live_pace {
                Role::Correct
            } else {
                Role::Muted
            },
        ),
    ];

    for (idx, (label, val, val_role)) in scalar_rows.into_iter().enumerate() {
        let y = left_area
            .y
            .saturating_add(2)
            .saturating_add(u16::try_from(idx).unwrap_or(0));
        if y >= left_area.bottom() {
            break;
        }
        let selected = app.settings_cursor == idx;
        let bg = if selected {
            palette.color(Role::SelectedBackground)
        } else {
            palette.color(Role::Background)
        };
        fill_rect(
            buffer,
            Rect::new(left_area.x, y, left_area.width, 1),
            Style::default().bg(bg),
        );
        if selected && let Some(cell) = buffer.cell_mut((left_area.x, y)) {
            cell.set_char('▎')
                .set_style(Style::default().bg(bg).fg(palette.color(Role::Focus)));
        }
        buffer.set_stringn(
            left_area.x.saturating_add(2),
            y,
            label,
            usize::from(left_area.width.saturating_sub(2)),
            Style::default()
                .bg(bg)
                .fg(palette.color(if selected {
                    Role::Text
                } else {
                    Role::Secondary
                }))
                .add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        );

        // Theme row includes live 5-swatch inline color preview!
        if idx == 3 {
            let mut spans = vec![Span::styled(
                format!("{val} "),
                Style::default()
                    .bg(bg)
                    .fg(palette.color(Role::Focus))
                    .add_modifier(Modifier::BOLD),
            )];
            for swatch_role in Palette::SWATCH_ROLES {
                spans.push(Span::styled(
                    "■",
                    Style::default().bg(bg).fg(palette.color(swatch_role)),
                ));
            }
            spans.push(Span::styled(" ", Style::default().bg(bg)));
            let rw = u16::try_from(val.chars().count() + 7).unwrap_or(0);
            if left_area.width > rw.saturating_add(10) {
                Paragraph::new(Line::from(spans)).render(
                    Rect::new(left_area.right().saturating_sub(rw), y, rw, 1),
                    buffer,
                );
            }
        } else {
            let val_s = format!("{val} ");
            let rw = u16::try_from(val_s.chars().count()).unwrap_or(0);
            if left_area.width > rw.saturating_add(10) {
                buffer.set_stringn(
                    left_area.right().saturating_sub(rw),
                    y,
                    &val_s,
                    usize::from(rw),
                    Style::default()
                        .bg(bg)
                        .fg(palette.color(val_role))
                        .add_modifier(if selected {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                );
            }
        }
    }

    // Right: Six Daily Activities (rows 6..12)
    buffer.set_stringn(
        right_area.x,
        right_area.y,
        "SIX DAILY ACTIVITIES",
        usize::from(right_area.width),
        Style::default()
            .bg(palette.color(Role::Background))
            .fg(palette.color(Role::Muted)),
    );

    for (i, a) in Activity::ALL.iter().enumerate() {
        let row_idx = i + 6;
        let y = right_area
            .y
            .saturating_add(2)
            .saturating_add(u16::try_from(i).unwrap_or(0));
        if y >= right_area.bottom() {
            break;
        }
        let selected = app.settings_cursor == row_idx;
        let enabled = app.config.activities.contains(a);
        let bg = if selected {
            palette.color(Role::SelectedBackground)
        } else {
            palette.color(Role::Background)
        };
        fill_rect(
            buffer,
            Rect::new(right_area.x, y, right_area.width, 1),
            Style::default().bg(bg),
        );
        if selected && let Some(cell) = buffer.cell_mut((right_area.x, y)) {
            cell.set_char('▎')
                .set_style(Style::default().bg(bg).fg(palette.color(Role::Focus)));
        }
        let dot = if enabled { "● " } else { "○ " };
        let line = Line::from(vec![
            Span::styled(
                dot,
                Style::default().bg(bg).fg(palette.color(if enabled {
                    Role::Correct
                } else {
                    Role::Faint
                })),
            ),
            Span::styled(
                a.label(),
                Style::default()
                    .bg(bg)
                    .fg(palette.color(if selected {
                        Role::Text
                    } else if enabled {
                        Role::Secondary
                    } else {
                        Role::Faint
                    }))
                    .add_modifier(if selected {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ),
        ]);
        Paragraph::new(line).render(
            Rect::new(
                right_area.x.saturating_add(2),
                y,
                right_area.width.saturating_sub(2),
                1,
            ),
            buffer,
        );

        let pct = format!("{}% ", a.default_weight() / 100);
        let pw = u16::try_from(pct.len()).unwrap_or(0);
        if right_area.width > pw.saturating_add(16) {
            buffer.set_stringn(
                right_area.right().saturating_sub(pw),
                y,
                &pct,
                usize::from(pw),
                Style::default().bg(bg).fg(palette.color(Role::Faint)),
            );
        }
    }
}

// ============================================================================
// Shared Text & Bar Helpers
// ============================================================================

fn block_bar(value: u64, max: u64, width: usize) -> String {
    if max == 0 || width == 0 {
        return String::new();
    }
    let halves = usize::try_from(
        u128::from(value.min(max)).saturating_mul(u128::try_from(width * 2).unwrap_or(0))
            / u128::from(max),
    )
    .unwrap_or(0);
    let full = (halves / 2).min(width);
    let has_half = halves % 2 == 1 && full < width;
    let empty = width
        .saturating_sub(full)
        .saturating_sub(usize::from(has_half));
    let mut out = String::with_capacity(width * 3);
    for _ in 0..full {
        out.push('█');
    }
    if has_half {
        out.push('▌');
    }
    for _ in 0..empty {
        out.push('░');
    }
    out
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

fn display_char(span: UnitSpan, col_idx: usize) -> char {
    match span {
        UnitSpan::AutoIndent { .. } => {
            // Subtle Strop-style vertical indent guide every 4 leading spaces.
            if col_idx.is_multiple_of(4) {
                '│'
            } else {
                ' '
            }
        }
        UnitSpan::Wrong { expected, .. }
        | UnitSpan::Correct { expected }
        | UnitSpan::Cursor { expected, .. }
        | UnitSpan::Pending { expected } => match expected {
            '\n' => '↵',
            '\t' => ' ',
            other => other,
        },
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
            let cw = char_w(display_char(spans[end], end.saturating_sub(start)));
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
    use crate::config::{Config, SourcesConfig, ThemeName};
    use crate::corpus::Corpus;
    use crate::store::ProfileSnapshot;

    #[test]
    fn tui_renders_all_five_editorial_studies_and_six_palettes() {
        let cfg = Config::default();
        let corpus = Corpus::load(&SourcesConfig::default());
        let mut app = App::new(cfg, ProfileSnapshot::default(), corpus, 20_000, 9);

        let area = Rect::new(0, 0, 100, 30);
        let mut buf = Buffer::empty(area);
        let mut rows = vec![LineRendition::Normal; 30];

        // 01 Today (borderless editorial plan + Law IV ribbon)
        paint(&mut buf, &mut rows, &app, TextSupport::DoubleHeight);
        let today_text: String = buf.content.iter().map(|c| c.symbol()).collect();
        assert!(today_text.contains("TODAY"));
        assert!(today_text.contains("Begin 15m session"));

        // 02 Practice (route line + progress rail + 2x DECDHL rows)
        app.handle(AppEvent::Enter);
        paint(&mut buf, &mut rows, &app, TextSupport::DoubleHeight);
        assert!(
            rows.contains(&LineRendition::DoubleHeightTop)
                && rows.contains(&LineRendition::DoubleHeightBottom),
            "expected native 2x double-height rows in Practice"
        );

        // Live pace toggle visibly updates the route line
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

        // 03 Summary, 04 Progress, 05 Settings across all 6 Wada/Strop palettes
        app.handle(AppEvent::Esc);
        app.handle(AppEvent::Char('q'));
        paint(&mut buf, &mut rows, &app, TextSupport::NormalOnly);
        app.handle(AppEvent::Char('p'));
        paint(&mut buf, &mut rows, &app, TextSupport::NormalOnly);
        app.handle(AppEvent::Esc);
        app.handle(AppEvent::Char('s'));
        for theme in [
            ThemeName::Copper,
            ThemeName::CopperLight,
            ThemeName::Hone,
            ThemeName::Kiln,
            ThemeName::Slate,
            ThemeName::Terminal,
        ] {
            app.config.theme = theme;
            paint(&mut buf, &mut rows, &app, TextSupport::NormalOnly);
        }
    }
}
