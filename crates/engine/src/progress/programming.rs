//! Read-only navigation. Only the selected row crosses into the frame.
use super::ProgressView;
use crate::{CoreError, Direction, Engine, invalid, navigation::cycle};
use cadence_core::{
    Layout,
    code::Mode,
    code_history::{PairReport, ProgressScope},
    progress::Track,
    word_window::Support,
};

/// One direction in one exact scope. No prompt identity or raw input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    /// Language-specific track.
    pub track: Track,
    /// Daily or standalone.
    pub mode: Mode,
    /// Profile layout for the current plan.
    pub layout: Layout,
    /// Live sessions considered, not necessarily contributing measurements.
    pub visited: usize,
    /// Policy limit on source sessions.
    pub horizon: usize,
    /// Policy support per side.
    pub minimum: Support,
    /// A restored backup cannot establish unseen material.
    pub restored: bool,
    /// Retained observations, checks and global exclusions for this pair.
    pub pair: PairReport,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Pages {
    scopes: Vec<ProgressScope>,
    selected: usize,
    row: usize,
}
impl Engine {
    /// Bind the read-only reports once at startup. No selection grants access
    /// to material or changes the programming plan.
    /// # Errors
    /// Reject a stale layout, late binding or an empty catalog.
    pub fn with_code_progress(mut self, scopes: Vec<ProgressScope>) -> Result<Self, CoreError> {
        if self.storage.is_some()
            || !self.progress.programming.scopes.is_empty()
            || scopes
                .iter()
                .any(|scope| Some(scope.layout) != self.layout || scope.rows.is_empty())
        {
            return Err(invalid("invalid programming progress scope"));
        }
        self.progress.programming.scopes = scopes;
        Ok(self)
    }
}
impl Pages {
    pub(crate) fn browse(&mut self, direction: Direction) {
        match direction {
            Direction::Left | Direction::Right => {
                self.selected = cycle(
                    self.selected,
                    self.scopes.len(),
                    direction == Direction::Right,
                );
                self.row = 0;
            }
            Direction::Up | Direction::Down => {
                if let Some(scope) = self.scopes.get(self.selected) {
                    self.row = cycle(self.row, scope.rows.len(), direction == Direction::Down);
                }
            }
        }
    }
    pub(crate) fn view(&self) -> ProgressView {
        let page = self.scopes.get(self.selected).and_then(|s| {
            Some(Page {
                track: s.track,
                mode: s.mode,
                layout: s.layout,
                visited: s.visited,
                horizon: s.horizon.get(),
                minimum: s.minimum,
                restored: s.restored,
                pair: *s.rows.get(self.row)?,
            })
        });
        ProgressView::Programming(page.map(Box::new))
    }
}
