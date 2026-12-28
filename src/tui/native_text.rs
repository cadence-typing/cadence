//! Terminal-native 2x double-height text lane allocator.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::text_protocol::{LineRendition, TextSupport};

pub(crate) const CELL_WIDTH: u16 = 2;
pub(crate) const CELL_HEIGHT: u16 = 2;

pub(crate) struct NativeText<'a> {
    viewport: Rect,
    buffer_area: Rect,
    rows: &'a mut [LineRendition],
    enabled: bool,
}

impl<'a> NativeText<'a> {
    pub(crate) fn new(
        support: TextSupport,
        viewport: Rect,
        buffer_area: Rect,
        rows: &'a mut [LineRendition],
    ) -> Self {
        rows.fill(LineRendition::Normal);
        let enabled = support == TextSupport::DoubleHeight
            && viewport.x == 0
            && buffer_area.x == 0
            && viewport.width == buffer_area.width
            && contains(buffer_area, viewport)
            && viewport
                .y
                .checked_add(viewport.height)
                .is_some_and(|bottom| usize::from(bottom) <= rows.len());
        Self {
            viewport,
            buffer_area,
            rows,
            enabled,
        }
    }

    pub(crate) const fn available(&self) -> bool {
        self.enabled
    }

    /// Reserve both top and bottom physical rows atomically as a DECDHL pair.
    pub(crate) fn pair(&mut self, buffer: &Buffer, area: Rect) -> Option<[Rect; 2]> {
        if !self.enabled
            || area.height < CELL_HEIGHT
            || !contains(self.viewport, area)
            || !contains(self.buffer_area, area)
            || !contains(buffer.area, area)
        {
            return None;
        }
        let right = area.x.checked_add(area.width)? / CELL_WIDTH;
        let left = area.x.div_ceil(CELL_WIDTH);
        let width = right.checked_sub(left)?;
        if width == 0 {
            return None;
        }
        let bottom = area.y.checked_add(1)?;
        let pair = [
            Rect::new(left, area.y, width, 1),
            Rect::new(left, bottom, width, 1),
        ];
        let end = bottom.checked_add(1)?;
        let rows = self.rows.get_mut(usize::from(area.y)..usize::from(end))?;
        rows.copy_from_slice(&[
            LineRendition::DoubleHeightTop,
            LineRendition::DoubleHeightBottom,
        ]);
        Some(pair)
    }
}

fn contains(outer: Rect, inner: Rect) -> bool {
    let Some(outer_right) = outer.x.checked_add(outer.width) else {
        return false;
    };
    let Some(outer_bottom) = outer.y.checked_add(outer.height) else {
        return false;
    };
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner
            .x
            .checked_add(inner.width)
            .is_some_and(|right| right <= outer_right)
        && inner
            .y
            .checked_add(inner.height)
            .is_some_and(|bottom| bottom <= outer_bottom)
}
