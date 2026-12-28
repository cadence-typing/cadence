//! DEC VT510 DECSWL/DECDHL line-rendition protocol and capability probe.

use std::fmt;
use std::io::{self, Write};

use crossterm::Command;
use crossterm::cursor::MoveTo;
use crossterm::execute;
use crossterm::style::{Attribute, ResetColor, SetAttribute};
use crossterm::terminal::{Clear, ClearType};

/// Per-row DEC line attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineRendition {
    Normal,
    DoubleHeightTop,
    DoubleHeightBottom,
}

/// Probed terminal support for native double-height (`DECDHL`) rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSupport {
    DoubleHeight,
    NormalOnly,
}

pub(crate) struct SetLineRendition(pub LineRendition);

impl Command for SetLineRendition {
    fn write_ansi(&self, writer: &mut impl fmt::Write) -> fmt::Result {
        writer.write_str(match self.0 {
            LineRendition::Normal => "\x1b#5",
            LineRendition::DoubleHeightTop => "\x1b#3",
            LineRendition::DoubleHeightBottom => "\x1b#4",
        })
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "native Windows console is unsupported",
        ))
    }
}

/// Probe in the alternate screen whether the terminal clamps logical width on DECDHL rows.
pub(crate) fn probe<W, Q>(writer: &mut W, columns: u16, mut position: Q) -> io::Result<TextSupport>
where
    W: Write,
    Q: FnMut() -> io::Result<(u16, u16)>,
{
    let Some(last_column) = columns.checked_sub(1) else {
        return Ok(TextSupport::NormalOnly);
    };
    let Some(half_last) = columns.checked_div(2).and_then(|half| half.checked_sub(1)) else {
        return Ok(TextSupport::NormalOnly);
    };
    let outcome = (|| {
        for (rendition, expected_column) in [
            (LineRendition::Normal, last_column),
            (LineRendition::DoubleHeightTop, half_last),
            (LineRendition::DoubleHeightBottom, half_last),
        ] {
            execute!(
                writer,
                MoveTo(0, 0),
                SetLineRendition(LineRendition::Normal),
                SetLineRendition(rendition),
                MoveTo(last_column, 0)
            )?;
            let reply = match position() {
                Ok(reply) => reply,
                Err(error)
                    if matches!(error.kind(), io::ErrorKind::Other | io::ErrorKind::TimedOut) =>
                {
                    return Ok(TextSupport::NormalOnly);
                }
                Err(error) => return Err(error),
            };
            if reply != (expected_column, 0) {
                return Ok(TextSupport::NormalOnly);
            }
        }
        Ok(TextSupport::DoubleHeight)
    })();
    let restored = execute!(
        writer,
        MoveTo(0, 0),
        SetLineRendition(LineRendition::Normal),
        SetAttribute(Attribute::Reset),
        ResetColor,
        Clear(ClearType::CurrentLine),
        MoveTo(0, 0)
    );
    restored?;
    outcome
}
