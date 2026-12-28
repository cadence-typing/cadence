//! Terminal-native 2x TUI layer (Alder palettes, DECDHL presenter, calm screens).

pub mod native_text;
pub mod presenter;
pub mod screens;
pub mod text_protocol;
pub mod theme;

use std::io::{self, Stdout};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crossterm::cursor::Show;
use crossterm::event::{
    DisableBracketedPaste, DisableFocusChange, EnableBracketedPaste, EnableFocusChange,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Size;
use signal_hook::{
    SigId,
    consts::{SIGINT, SIGTERM},
    low_level::unregister,
};

pub use presenter::Presenter;
pub use screens::paint;
pub use text_protocol::{LineRendition, TextSupport};

/// RAII terminal guard owning raw mode, alternate screen, DECDHL probe, and clean restore.
pub struct TerminalGuard {
    interrupted: Arc<AtomicBool>,
    terminated: Arc<AtomicBool>,
    signal_ids: Vec<SigId>,
    presenter: Presenter<Stdout>,
    restored: bool,
}

impl TerminalGuard {
    pub fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(err) = execute!(
            stdout,
            EnterAlternateScreen,
            EnableBracketedPaste,
            EnableFocusChange
        ) {
            drop(disable_raw_mode());
            return Err(err);
        }
        let (columns, rows) = match crossterm::terminal::size() {
            Ok(sz) => sz,
            Err(err) => {
                drop(restore_raw(&mut stdout));
                return Err(err);
            }
        };
        let support = text_protocol::probe(&mut stdout, columns, crossterm::cursor::position)
            .unwrap_or(TextSupport::NormalOnly);
        let presenter = Presenter::new(stdout, Size::new(columns, rows), support);
        let interrupted = Arc::new(AtomicBool::new(false));
        let terminated = Arc::new(AtomicBool::new(false));
        let mut signal_ids = Vec::new();
        for (sig, flag) in [
            (SIGINT, Arc::clone(&interrupted)),
            (SIGTERM, Arc::clone(&terminated)),
        ] {
            if let Ok(id) = signal_hook::flag::register(sig, flag) {
                signal_ids.push(id);
            }
        }
        Ok(Self {
            interrupted,
            terminated,
            signal_ids,
            presenter,
            restored: false,
        })
    }

    #[must_use]
    pub const fn text_support(&self) -> TextSupport {
        self.presenter.text_support()
    }

    #[must_use]
    pub fn signaled(&self) -> bool {
        self.interrupted.load(Ordering::Relaxed) || self.terminated.load(Ordering::Relaxed)
    }

    pub fn draw<P>(&mut self, painter: P) -> io::Result<()>
    where
        P: FnOnce(&mut Buffer, &mut [LineRendition]),
    {
        let size = self.presenter.size()?;
        self.presenter.draw(size, painter)
    }

    pub fn restore(&mut self) -> io::Result<()> {
        if self.restored {
            return Ok(());
        }
        self.restored = true;
        for id in self.signal_ids.drain(..) {
            unregister(id);
        }
        let rows_res = self.presenter.restore_rows();
        let raw_res = restore_raw(&mut io::stdout());
        rows_res.and(raw_res)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        drop(self.restore());
    }
}

fn restore_raw(stdout: &mut Stdout) -> io::Result<()> {
    let exec_res = execute!(
        stdout,
        Show,
        DisableBracketedPaste,
        DisableFocusChange,
        LeaveAlternateScreen
    );
    let mode_res = disable_raw_mode();
    exec_res.and(mode_res)
}
