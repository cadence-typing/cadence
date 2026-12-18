//! Resolve the programming projection outside practice, on the same profile
//! snapshot as the language selection. Never infer code from plain prose.
use crate::{
    Material,
    cli::{Options, PackChoice},
};
use cadence_core::Layout;
use cadence_core::code::{Language, Mode, Setting};
use cadence_data::retirement::{Checks, Outcome};
use cadence_data::{Programming, Queries};
use cadence_engine::{Engine, programming::Receipt};
use cadence_runtime::SaveWorker;
use cadence_trainer::coaching::code::{self, Authority};
use cadence_trainer::{TrainerPolicy, packs::bank::Bank};
use std::error::Error;

pub(crate) enum Host<'a> {
    Live(&'a mut SaveWorker),
    Synthetic,
}

/// The only distinction between live and synthetic planning is the effect
/// port. Opening a live generation consumes no snippet or score identity.
pub(crate) fn attach(
    engine: Engine,
    options: &Options,
    policy: &TrainerPolicy,
    startup: &cadence_data::StoreBootstrap,
    day: i64,
    host: Host<'_>,
) -> Result<Engine, Box<dyn Error>> {
    let engine = engine.with_code_progress(startup.code_progress.clone())?;
    let Some(history) = &startup.code else {
        return Ok(engine);
    };
    let query = history.query();
    let (mode, language) = match (&options.pack, options.track) {
        (Some(PackChoice::Coach(lang)), None) => (Mode::Pack, Some(*lang)),
        (None, None) => (
            Mode::Daily,
            cadence_core::code::language(options.programming, startup.prior_language),
        ),
        (Some(PackChoice::Plain(_)), None) | (_, Some(_)) => {
            return Err("unexpected programming evidence".into());
        }
    };
    if query.mode != mode
        || Some(query.revision.language) != language
        || query.layout != options.layout
    {
        return Err("stale programming scope".into());
    }
    let today = cadence_core::UtcDay::from_days_since_epoch(day)?;
    let authority = match host {
        Host::Synthetic => Authority::Unavailable,
        Host::Live(writer) => {
            use cadence_core::word_window::Stage;
            if code::recommend(policy, history, today)?
                .is_some_and(|f| matches!(f.stage, Stage::Baseline | Stage::FollowUp))
            {
                match writer.open_checks(startup.next_session)? {
                    Checks::Ready { run, retired } => Authority::Live(run, retired),
                    Checks::Restored => Authority::Unavailable,
                }
            } else {
                Authority::Unavailable
            }
        }
    };
    let agenda = code::prepare(policy, history, today, engine.plan_seed(), authority)?;
    Ok(engine.with_programming(agenda, query.revision.language, startup.next_session, today)?)
}

/// Neither a failed transaction nor a conflicting receipt is a grant.
pub(crate) fn receipt((owner, result): cadence_runtime::writer::CheckAnswer) -> Receipt {
    match result {
        Ok(Outcome::Recorded | Outcome::Replay) => Receipt::Committed(owner),
        Ok(Outcome::Refused) | Err(_) => Receipt::Refused(owner),
    }
}

impl Material {
    pub(crate) fn queries(
        &self,
        options: &Options,
        policy: &TrainerPolicy,
        layout: Option<Layout>,
    ) -> Result<Queries, Box<dyn Error>> {
        let Some(layout) = layout else {
            return Ok(Queries::default());
        };
        let (setting, mode) = match (&options.pack, options.track) {
            (Some(PackChoice::Coach(language)), None) => (Setting::Fixed(*language), Mode::Pack),
            (None, None) => (options.programming, Mode::Daily),
            (Some(PackChoice::Plain(_)), None) | (_, Some(_)) => (Setting::Off, Mode::Track),
        };
        let mut catalogs = Vec::new();
        for language in [Language::Rust, Language::Shell] {
            let bank = Bank::shipped(language)?;
            for source in [Mode::Daily, Mode::Pack] {
                catalogs.push(bank.query(policy, layout, source)?);
            }
        }
        let programming = Some(Programming {
            setting,
            mode,
            catalogs,
            minimum: cadence_trainer::coaching::measurement(policy).minimum,
        });
        Ok(Queries {
            words: self.word_query(options, policy, Some(layout))?,
            programming,
        })
    }
}
