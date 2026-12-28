//! Pure single-struct application reducer (`App::handle`).
//!
//! No terminal or SQLite I/O happens inside `App::handle`: state transitions
//! return typed `Effect` commands executed synchronously by `main.rs` at
//! exercise/config boundaries.

use std::collections::HashMap;

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::activities::{ActivityGenerator, ExercisePrompt};
use crate::calculus::{
    Activity, DeficitRow, normalized_shares_bps, plan_daily_session, step_pace, update_deficits,
};
use crate::config::Config;
use crate::corpus::Corpus;
use crate::ledger::{CorrectionMode, ExerciseSummary, Ledger, LedgerEvent, SkillObservation};
use crate::store::ProfileSnapshot;

/// Active screen in the daily loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Today,
    Practice,
    Summary,
    Progress,
    Settings,
}

/// Normalized input events fed into `App::handle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEvent {
    Char(char),
    Enter,
    Backspace,
    DeleteWord,
    Tab,
    Esc,
    Up,
    Down,
    Left,
    Right,
    Tick { delta_us: u64 },
    FocusLost,
    Quit,
}

/// Synchronous side effects requested by the reducer (executed outside keystroke hot path).
#[derive(Debug, Clone)]
pub enum Effect {
    SaveExercise {
        activity: Activity,
        today: u64,
        session_seq: u64,
        observations: Vec<SkillObservation>,
        lexemes: Vec<(String, bool)>,
    },
    CommitSession {
        day: u64,
        duration_sec: u64,
        summary: ExerciseSummary,
        per_activity: Vec<(Activity, u64, ExerciseSummary)>,
        deficits: HashMap<Activity, i64>,
        pace_targets: HashMap<Activity, u64>,
    },
    SaveConfig(Config),
}

/// One scheduled phase inside a practice session.
#[derive(Debug, Clone)]
pub struct PhaseState {
    pub activity: Activity,
    pub target_sec: u64,
    pub elapsed_us: u64,
    pub summary: ExerciseSummary,
    pub exercises_done: u32,
}

/// Active practice session state.
#[derive(Debug, Clone)]
pub struct SessionState {
    pub phases: Vec<PhaseState>,
    pub phase_idx: usize,
    pub prompt: ExercisePrompt,
    pub ledger: Ledger,
    pub paused: bool,
    pub started_typing: bool,
    pub missed_words: Vec<String>,
}

/// Summary displayed after a session finishes.
#[derive(Debug, Clone)]
pub struct SessionSummaryView {
    pub total: ExerciseSummary,
    pub duration_sec: u64,
    /// `(activity, seconds, summary, prev_pace_target, next_pace_target)`
    pub per_activity: Vec<(Activity, u64, ExerciseSummary, u64, u64)>,
    pub missed_words: Vec<String>,
}

/// Total number of interactive rows in Settings (6 scalar knobs + 6 activity toggles).
pub const SETTINGS_ROWS: usize = 12;

/// Complete application state owned by the reducer.
pub struct App {
    pub screen: Screen,
    pub config: Config,
    pub profile: ProfileSnapshot,
    pub corpus: Corpus,
    pub today: u64,
    pub planned_phases: Vec<(Activity, u64)>,
    pub session: Option<SessionState>,
    pub last_summary: Option<SessionSummaryView>,
    pub settings_cursor: usize,
    pub status_notice: Option<String>,
    pub should_quit: bool,
    generator: ActivityGenerator,
    rng: ChaCha8Rng,
}

impl App {
    #[must_use]
    pub fn new(
        config: Config,
        profile: ProfileSnapshot,
        corpus: Corpus,
        today: u64,
        seed: u64,
    ) -> Self {
        let planned_phases = plan_daily_session(
            &config.activities,
            &profile.deficits,
            config.daily_seconds(),
        );
        Self {
            screen: Screen::Today,
            config,
            profile,
            corpus,
            today,
            planned_phases,
            session: None,
            last_summary: None,
            settings_cursor: 0,
            status_notice: None,
            should_quit: false,
            generator: ActivityGenerator::new(),
            rng: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    /// Refresh today's planned phases after config or profile changes.
    pub fn replan_today(&mut self) {
        self.planned_phases = plan_daily_session(
            &self.config.activities,
            &self.profile.deficits,
            self.config.daily_seconds(),
        );
    }

    /// Pure state reducer returning any persistence effects to run synchronously.
    pub fn handle(&mut self, event: AppEvent) -> Vec<Effect> {
        let mut effects = Vec::new();
        if event == AppEvent::Quit {
            if self.screen == Screen::Practice {
                self.finish_session(&mut effects);
            }
            self.should_quit = true;
            return effects;
        }
        match self.screen {
            Screen::Today => self.handle_today(event),
            Screen::Practice => self.handle_practice(event, &mut effects),
            Screen::Summary => self.handle_summary(event),
            Screen::Progress => self.handle_progress(event),
            Screen::Settings => self.handle_settings(event, &mut effects),
        }
        effects
    }

    fn handle_today(&mut self, event: AppEvent) {
        self.status_notice = None;
        match event {
            AppEvent::Enter => {
                let phases = self.planned_phases.clone();
                if !phases.is_empty() {
                    self.start_session(phases);
                }
            }
            AppEvent::Char('p') => self.screen = Screen::Progress,
            AppEvent::Char('s') => self.screen = Screen::Settings,
            AppEvent::Char('q') => self.should_quit = true,
            AppEvent::Char(c) if ('1'..='6').contains(&c) => {
                let idx = usize::from((c as u8).saturating_sub(b'1'));
                if let Some(activity) = Activity::from_id(idx) {
                    self.start_session(vec![(activity, 180)]);
                }
            }
            AppEvent::Char(_)
            | AppEvent::Backspace
            | AppEvent::DeleteWord
            | AppEvent::Tab
            | AppEvent::Esc
            | AppEvent::Up
            | AppEvent::Down
            | AppEvent::Left
            | AppEvent::Right
            | AppEvent::Tick { .. }
            | AppEvent::FocusLost
            | AppEvent::Quit => {}
        }
    }

    fn start_session(&mut self, plan: Vec<(Activity, u64)>) {
        let phases: Vec<PhaseState> = plan
            .into_iter()
            .map(|(activity, target_sec)| PhaseState {
                activity,
                target_sec,
                elapsed_us: 0,
                summary: ExerciseSummary::default(),
                exercises_done: 0,
            })
            .collect();
        let Some(first) = phases.first() else {
            return;
        };
        let prompt = self.generator.next_prompt(
            first.activity,
            &self.corpus,
            &self.profile,
            self.today,
            &mut self.rng,
        );
        let ledger = Ledger::new(
            &prompt.text,
            first.activity.uses_auto_indent(),
            self.config.correction_mode,
            first.activity.enter_to_submit(),
        );
        self.session = Some(SessionState {
            phases,
            phase_idx: 0,
            prompt,
            ledger,
            paused: false,
            started_typing: false,
            missed_words: Vec::new(),
        });
        self.screen = Screen::Practice;
    }

    fn handle_practice(&mut self, event: AppEvent, effects: &mut Vec<Effect>) {
        let Some(sess) = self.session.as_mut() else {
            self.screen = Screen::Today;
            return;
        };

        if event == AppEvent::FocusLost {
            sess.paused = true;
            return;
        }

        if sess.paused {
            match event {
                AppEvent::Enter | AppEvent::Esc | AppEvent::Char('r') => {
                    sess.paused = false;
                }
                AppEvent::Char('n') => {
                    sess.paused = false;
                    self.advance_phase(effects);
                }
                AppEvent::Char('q') => {
                    self.finish_session(effects);
                }
                AppEvent::Char(_)
                | AppEvent::Backspace
                | AppEvent::DeleteWord
                | AppEvent::Tab
                | AppEvent::Up
                | AppEvent::Down
                | AppEvent::Left
                | AppEvent::Right
                | AppEvent::Tick { .. }
                | AppEvent::FocusLost
                | AppEvent::Quit => {}
            }
            return;
        }

        match event {
            AppEvent::Esc => {
                sess.paused = true;
            }
            AppEvent::Tick { delta_us } => {
                if sess.started_typing {
                    sess.ledger.add_active_us(delta_us);
                    if let Some(phase) = sess.phases.get_mut(sess.phase_idx) {
                        phase.elapsed_us = phase.elapsed_us.saturating_add(delta_us);
                    }
                }
            }
            AppEvent::Char(ch) => {
                sess.started_typing = true;
                sess.ledger.step(LedgerEvent::Insert(ch));
                if sess.ledger.is_complete() {
                    self.complete_exercise(effects);
                }
            }
            AppEvent::Enter => {
                let activity = sess
                    .phases
                    .get(sess.phase_idx)
                    .map_or(Activity::Prose, |p| p.activity);
                if activity.enter_to_submit() {
                    if sess.ledger.submit() {
                        self.complete_exercise(effects);
                    }
                } else {
                    sess.started_typing = true;
                    sess.ledger.step(LedgerEvent::Insert('\n'));
                    if sess.ledger.is_complete() {
                        self.complete_exercise(effects);
                    }
                }
            }
            AppEvent::Backspace => {
                sess.ledger.step(LedgerEvent::Backspace);
            }
            AppEvent::DeleteWord => {
                sess.ledger.step(LedgerEvent::DeleteWord);
            }
            AppEvent::Tab => {
                sess.ledger.step(LedgerEvent::AutoIndent);
            }
            AppEvent::Up
            | AppEvent::Down
            | AppEvent::Left
            | AppEvent::Right
            | AppEvent::FocusLost
            | AppEvent::Quit => {}
        }
    }

    fn complete_exercise(&mut self, effects: &mut Vec<Effect>) {
        let Some(sess) = self.session.as_mut() else {
            return;
        };
        let summary = sess.ledger.summary();
        let observations = sess.ledger.observations().to_vec();
        let lexemes = sess.ledger.lexeme_outcomes();
        for (word, clean) in &lexemes {
            if !clean && !sess.missed_words.contains(word) && sess.missed_words.len() < 12 {
                sess.missed_words.push(word.clone());
            }
        }
        let Some(phase) = sess.phases.get_mut(sess.phase_idx) else {
            return;
        };
        let activity = phase.activity;
        phase.summary = phase.summary.combine(summary);
        phase.exercises_done = phase.exercises_done.saturating_add(1);
        let phase_done = phase.elapsed_us >= phase.target_sec.saturating_mul(1_000_000);

        effects.push(Effect::SaveExercise {
            activity,
            today: self.today,
            session_seq: self.profile.session_count.saturating_add(1),
            observations,
            lexemes,
        });

        if phase_done {
            self.advance_phase(effects);
        } else {
            let next_prompt = self.generator.next_prompt(
                activity,
                &self.corpus,
                &self.profile,
                self.today,
                &mut self.rng,
            );
            let next_ledger = Ledger::new(
                &next_prompt.text,
                activity.uses_auto_indent(),
                self.config.correction_mode,
                activity.enter_to_submit(),
            );
            if let Some(s) = self.session.as_mut() {
                s.prompt = next_prompt;
                s.ledger = next_ledger;
                s.started_typing = false;
            }
        }
    }

    fn advance_phase(&mut self, effects: &mut Vec<Effect>) {
        let next_idx = match self.session.as_ref() {
            Some(s) => s.phase_idx.saturating_add(1),
            None => return,
        };
        let next_activity = self
            .session
            .as_ref()
            .and_then(|s| s.phases.get(next_idx))
            .map(|p| p.activity);

        match next_activity {
            Some(activity) => {
                let next_prompt = self.generator.next_prompt(
                    activity,
                    &self.corpus,
                    &self.profile,
                    self.today,
                    &mut self.rng,
                );
                let next_ledger = Ledger::new(
                    &next_prompt.text,
                    activity.uses_auto_indent(),
                    self.config.correction_mode,
                    activity.enter_to_submit(),
                );
                if let Some(s) = self.session.as_mut() {
                    s.phase_idx = next_idx;
                    s.prompt = next_prompt;
                    s.ledger = next_ledger;
                    s.started_typing = false;
                }
            }
            None => self.finish_session(effects),
        }
    }

    fn finish_session(&mut self, effects: &mut Vec<Effect>) {
        let Some(sess) = self.session.take() else {
            self.screen = Screen::Today;
            return;
        };

        let mut total = ExerciseSummary::default();
        let mut total_sec = 0u64;
        let mut per_activity_commit = Vec::new();
        let mut per_activity_view = Vec::new();
        let mut served_by_activity: HashMap<Activity, u64> = HashMap::new();
        let pace_cfg = self.config.pace_config();
        let mut next_pace = self.profile.pace_targets.clone();

        for phase in &sess.phases {
            let phase_summary = if phase.activity == sess.prompt.activity
                && sess.ledger.first_attempted() > 0
                && !sess.ledger.is_complete()
            {
                phase.summary.combine(sess.ledger.summary())
            } else {
                phase.summary
            };
            let sec = (phase.elapsed_us / 1_000_000).max(u64::from(phase_summary.attempted > 0));
            if phase_summary.attempted == 0 && sec == 0 {
                continue;
            }
            total = total.combine(phase_summary);
            total_sec = total_sec.saturating_add(sec);
            *served_by_activity.entry(phase.activity).or_insert(0) += sec;

            let cur_target = next_pace.get(&phase.activity).copied().unwrap_or(0);
            let observed_wpm = phase_summary.net_wpm_x10() / 10;
            let updated_target = if phase_summary.attempted >= 20 {
                step_pace(
                    cur_target,
                    observed_wpm,
                    phase_summary.accuracy_bps(),
                    pace_cfg,
                )
            } else {
                cur_target
            };
            if updated_target > 0 {
                next_pace.insert(phase.activity, updated_target);
            }
            per_activity_commit.push((phase.activity, sec, phase_summary));
            per_activity_view.push((
                phase.activity,
                sec,
                phase_summary,
                cur_target,
                updated_target,
            ));
        }

        // Update Law IV multi-day cumulative deficits across all enabled activities.
        let shares = normalized_shares_bps(&self.config.activities);
        let rows: Vec<DeficitRow> = shares
            .iter()
            .map(|&(a, share_bps)| DeficitRow {
                id: a.id(),
                share_bps,
                deficit: self.profile.deficits.get(&a).copied().unwrap_or(0),
            })
            .collect();
        let served: Vec<u64> = shares
            .iter()
            .map(|(a, _)| served_by_activity.get(a).copied().unwrap_or(0))
            .collect();
        let updated_rows = update_deficits(&rows, &served, total_sec);
        let mut next_deficits = self.profile.deficits.clone();
        for row in updated_rows {
            if let Some(a) = Activity::from_id(row.id) {
                next_deficits.insert(a, row.deficit);
            }
        }

        if total.attempted > 0 {
            self.profile.deficits = next_deficits.clone();
            self.profile.pace_targets = next_pace.clone();
            self.profile.session_count = self.profile.session_count.saturating_add(1);
            effects.push(Effect::CommitSession {
                day: self.today,
                duration_sec: total_sec,
                summary: total,
                per_activity: per_activity_commit,
                deficits: next_deficits,
                pace_targets: next_pace,
            });
        }

        self.last_summary = Some(SessionSummaryView {
            total,
            duration_sec: total_sec,
            per_activity: per_activity_view,
            missed_words: sess.missed_words,
        });
        self.replan_today();
        self.screen = Screen::Summary;
    }

    fn handle_summary(&mut self, event: AppEvent) {
        match event {
            AppEvent::Enter | AppEvent::Esc => self.screen = Screen::Today,
            AppEvent::Char('p') => self.screen = Screen::Progress,
            AppEvent::Char('q') => self.should_quit = true,
            AppEvent::Char(_)
            | AppEvent::Backspace
            | AppEvent::DeleteWord
            | AppEvent::Tab
            | AppEvent::Up
            | AppEvent::Down
            | AppEvent::Left
            | AppEvent::Right
            | AppEvent::Tick { .. }
            | AppEvent::FocusLost
            | AppEvent::Quit => {}
        }
    }

    fn handle_progress(&mut self, event: AppEvent) {
        match event {
            AppEvent::Enter | AppEvent::Esc => self.screen = Screen::Today,
            AppEvent::Char('q') => self.should_quit = true,
            AppEvent::Char(_)
            | AppEvent::Backspace
            | AppEvent::DeleteWord
            | AppEvent::Tab
            | AppEvent::Up
            | AppEvent::Down
            | AppEvent::Left
            | AppEvent::Right
            | AppEvent::Tick { .. }
            | AppEvent::FocusLost
            | AppEvent::Quit => {}
        }
    }

    fn handle_settings(&mut self, event: AppEvent, effects: &mut Vec<Effect>) {
        match event {
            AppEvent::Esc => {
                self.screen = Screen::Today;
            }
            AppEvent::Char('q') => self.should_quit = true,
            AppEvent::Up | AppEvent::Char('k') => {
                self.settings_cursor = self.settings_cursor.saturating_sub(1);
            }
            AppEvent::Down | AppEvent::Char('j') => {
                if self.settings_cursor + 1 < SETTINGS_ROWS {
                    self.settings_cursor += 1;
                }
            }
            AppEvent::Left | AppEvent::Char('h') => {
                self.adjust_setting(false, effects);
            }
            AppEvent::Right | AppEvent::Enter | AppEvent::Char(' ') | AppEvent::Char('l') => {
                self.adjust_setting(true, effects);
            }
            AppEvent::Char(_)
            | AppEvent::Backspace
            | AppEvent::DeleteWord
            | AppEvent::Tab
            | AppEvent::Tick { .. }
            | AppEvent::FocusLost
            | AppEvent::Quit => {}
        }
    }

    fn adjust_setting(&mut self, forward: bool, effects: &mut Vec<Effect>) {
        match self.settings_cursor {
            0 => {
                self.config.daily_minutes = if forward {
                    self.config.daily_minutes.step_up()
                } else {
                    self.config.daily_minutes.step_down()
                };
            }
            1 => {
                self.config.accuracy_target_pct = if forward {
                    self.config.accuracy_target_pct.step_up()
                } else {
                    self.config.accuracy_target_pct.step_down()
                };
            }
            2 => {
                self.config.correction_mode = match self.config.correction_mode {
                    CorrectionMode::Required => CorrectionMode::Flow,
                    CorrectionMode::Flow => CorrectionMode::Required,
                };
            }
            3 => {
                self.config.theme = if forward {
                    self.config.theme.next()
                } else {
                    self.config.theme.prev()
                };
            }
            4 => {
                self.config.text_size = if forward {
                    self.config.text_size.next()
                } else {
                    self.config.text_size.prev()
                };
            }
            5 => {
                self.config.show_live_pace = !self.config.show_live_pace;
            }
            idx @ 6..=11 => {
                if let Some(activity) = Activity::from_id(idx - 6) {
                    self.config.toggle_activity(activity);
                }
            }
            _ => return,
        }
        self.config.normalize();
        self.replan_today();
        self.status_notice = Some("Saved".to_string());
        effects.push(Effect::SaveConfig(self.config.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SourcesConfig;

    #[test]
    fn daily_session_flow_commits_and_updates_deficits() {
        let cfg = Config::default();
        let corpus = Corpus::load(&SourcesConfig::default());
        let mut app = App::new(cfg, ProfileSnapshot::default(), corpus, 20_000, 7);

        assert_eq!(app.screen, Screen::Today);
        assert_eq!(app.planned_phases.iter().map(|(_, s)| *s).sum::<u64>(), 900);

        // Start session
        app.handle(AppEvent::Enter);
        assert_eq!(app.screen, Screen::Practice);

        // Type first few chars of prompt
        let first_char = app
            .session
            .as_ref()
            .unwrap()
            .prompt
            .text
            .chars()
            .next()
            .unwrap();
        app.handle(AppEvent::Tick { delta_us: 100_000 });
        app.handle(AppEvent::Char(first_char));
        app.handle(AppEvent::Tick {
            delta_us: 1_500_000,
        });

        // Pause and quit to Summary
        app.handle(AppEvent::Esc);
        assert!(app.session.as_ref().unwrap().paused);
        let effects = app.handle(AppEvent::Char('q'));
        assert_eq!(app.screen, Screen::Summary);
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, Effect::CommitSession { .. })),
            "expected CommitSession effect"
        );
    }

    #[test]
    fn settings_changes_immediately_update_config_and_emit_save() {
        let cfg = Config::default();
        let corpus = Corpus::load(&SourcesConfig::default());
        let mut app = App::new(cfg, ProfileSnapshot::default(), corpus, 20_000, 1);

        app.handle(AppEvent::Char('s'));
        assert_eq!(app.screen, Screen::Settings);
        // Row 0: daily_minutes 15 -> 20
        let effects = app.handle(AppEvent::Right);
        assert_eq!(app.config.daily_minutes.get(), 20);
        assert_eq!(
            app.planned_phases.iter().map(|(_, s)| *s).sum::<u64>(),
            1200
        );
        assert!(matches!(effects.as_slice(), [Effect::SaveConfig(_)]));
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum EffectKind {
        SaveExercise,
        CommitSession,
        SaveConfig,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct AppObs {
        screen: Screen,
        has_session: bool,
        paused: bool,
        daily_minutes: u16,
        should_quit: bool,
    }

    #[derive(Debug, Clone, Copy, tauten::Conform)]
    struct AppReducerMachine;

    #[derive(Debug, Clone)]
    struct ModelBox {
        obs: AppObs,
        trace: Vec<AppEvent>,
    }

    impl PartialEq for ModelBox {
        fn eq(&self, other: &Self) -> bool {
            self.obs == other.obs
        }
    }

    fn replay_app(trace: &[AppEvent]) -> (AppObs, Vec<EffectKind>) {
        let corpus = Corpus::embedded();
        let mut app = App::new(
            Config::default(),
            ProfileSnapshot::default(),
            corpus,
            20_000,
            42,
        );
        let mut last_effects = Vec::new();
        for &ev in trace {
            last_effects = app
                .handle(ev)
                .into_iter()
                .map(|e| match e {
                    Effect::SaveExercise { .. } => EffectKind::SaveExercise,
                    Effect::CommitSession { .. } => EffectKind::CommitSession,
                    Effect::SaveConfig(_) => EffectKind::SaveConfig,
                })
                .collect();
        }
        let obs = AppObs {
            screen: app.screen,
            has_session: app.session.is_some(),
            paused: app.session.as_ref().is_some_and(|s| s.paused),
            daily_minutes: app.config.daily_minutes.get(),
            should_quit: app.should_quit,
        };
        (obs, last_effects)
    }

    impl tauten::machine::Machine for AppReducerMachine {
        type State = ModelBox;
        type Event = AppEvent;
        type Command = EffectKind;

        fn step(state: &Self::State, event: Self::Event) -> (Self::State, Vec<Self::Command>) {
            let mut next_trace = state.trace.clone();
            next_trace.push(event);
            let (obs, cmds) = replay_app(&next_trace);
            (
                ModelBox {
                    obs,
                    trace: next_trace,
                },
                cmds,
            )
        }

        fn invariant(state: &Self::State) -> bool {
            (5..=60).contains(&state.obs.daily_minutes)
                && (state.obs.screen != Screen::Practice || state.obs.has_session)
                && (!state.obs.paused || state.obs.has_session)
        }
    }

    struct LiveAppDriver {
        app: App,
        world_effects: Vec<EffectKind>,
    }

    impl tauten::machine::WorldDriver<AppReducerMachine> for LiveAppDriver {
        fn state(&self) -> ModelBox {
            ModelBox {
                obs: AppObs {
                    screen: self.app.screen,
                    has_session: self.app.session.is_some(),
                    paused: self.app.session.as_ref().is_some_and(|s| s.paused),
                    daily_minutes: self.app.config.daily_minutes.get(),
                    should_quit: self.app.should_quit,
                },
                trace: Vec::new(),
            }
        }

        fn handle(&mut self, event: AppEvent) -> Result<(), String> {
            for eff in self.app.handle(event) {
                self.world_effects.push(match eff {
                    Effect::SaveExercise { .. } => EffectKind::SaveExercise,
                    Effect::CommitSession { .. } => EffectKind::CommitSession,
                    Effect::SaveConfig(_) => EffectKind::SaveConfig,
                });
            }
            Ok(())
        }

        fn drain_world_log(&mut self) -> Vec<EffectKind> {
            std::mem::take(&mut self.world_effects)
        }
    }

    #[test]
    fn app_reducer_world_driver_conformance_replay() {
        use std::time::Duration;
        use tauten::durable::SharedManualClock;
        use tauten::machine::Conform;

        let clock = SharedManualClock::at_secs(1_767_225_600);
        let t0 = clock.now();
        clock.advance(Duration::from_millis(250));
        let delta_us = u64::try_from(clock.now().duration_since(t0).unwrap().as_micros()).unwrap();

        let (init_obs, _) = replay_app(&[]);
        let initial = ModelBox {
            obs: init_obs,
            trace: Vec::new(),
        };
        let mut driver = LiveAppDriver {
            app: App::new(
                Config::default(),
                ProfileSnapshot::default(),
                Corpus::embedded(),
                20_000,
                42,
            ),
            world_effects: Vec::new(),
        };

        let events = [
            AppEvent::Char('s'),
            AppEvent::Right, // daily_minutes 15 -> 20 + SaveConfig
            AppEvent::Esc,   // back to Today
            AppEvent::Enter, // start Practice
            AppEvent::Tick { delta_us },
            AppEvent::Esc,       // pause
            AppEvent::Char('q'), // commit session -> Summary
        ];

        let final_state =
            AppReducerMachine::verify_conformance(initial, &mut driver, &events).unwrap();
        assert_eq!(final_state.obs.screen, Screen::Summary);
        assert_eq!(final_state.obs.daily_minutes, 20);
    }
}
