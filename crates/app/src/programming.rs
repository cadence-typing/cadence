//! Resolve the programming projection outside practice, on the same profile
//! snapshot as the language selection. Never infer code from plain prose.
use crate::{
    Material,
    cli::{Options, PackChoice},
};
use cadence_core::Layout;
use cadence_core::code::{Language, Mode, Setting};
use cadence_data::{Programming, Queries};
use cadence_trainer::{TrainerPolicy, packs::bank::Bank};
use std::error::Error;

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
        let query = |language, mode| Bank::shipped(language)?.query(policy, layout, mode);
        let programming = match (&options.pack, options.track) {
            (Some(PackChoice::Coach(language)), None) => {
                Some(Programming::Fixed(query(*language, Mode::Pack)?))
            }
            (None, None) => match options.programming {
                Setting::Off => None,
                Setting::Fixed(language) => Some(Programming::Fixed(query(language, Mode::Daily)?)),
                Setting::Alternate => Some(Programming::Alternate {
                    rust: query(Language::Rust, Mode::Daily)?,
                    shell: query(Language::Shell, Mode::Daily)?,
                }),
            },
            (Some(PackChoice::Plain(_)), None) | (_, Some(_)) => None,
        };
        Ok(Queries {
            words: self.word_query(options, policy, Some(layout))?,
            programming,
        })
    }
}
