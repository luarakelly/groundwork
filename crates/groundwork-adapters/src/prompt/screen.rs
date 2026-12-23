//! Drawing a prompt's view in the terminal, redrawn in place after each key.

use std::io::{IsTerminal, Write, stdout};

use anyhow::{Result, anyhow, bail};
use crossterm::cursor::{Hide, MoveToColumn, MoveUp, Show};
use crossterm::event::{self, Event as TermEvent, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::terminal::{self, Clear, ClearType, disable_raw_mode, enable_raw_mode};
use crossterm::{execute, queue};

use super::widgets::{Event, Key, Line, Prompt, Tone, View};

/// Raw mode for as long as a prompt runs, and the cursor shown again after it, even on an error.
struct Raw;

impl Raw {
    fn on() -> Result<Raw> {
        if !std::io::stdin().is_terminal() {
            bail!("there's no terminal to ask in: give the answers with --answers <file>");
        }
        enable_raw_mode()?;
        Ok(Raw)
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), Show);
    }
}

fn key(k: KeyEvent) -> Option<Key> {
    Some(match k.code {
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::Esc => Key::Esc,
        KeyCode::Tab => Key::Tab,
        _ => return None,
    })
}

/// The rows a line takes, wrapped at the terminal's width.
fn rows(line: &Line, cols: usize) -> usize {
    line.width().max(1).div_ceil(cols)
}

pub struct Screen {
    /// Rows drawn last time, and the row the cursor was left on.
    drawn: usize,
    cursor_row: usize,
}

impl Screen {
    pub fn new() -> Screen {
        Screen { drawn: 0, cursor_row: 0 }
    }

    fn cols() -> usize {
        terminal::size().map(|(c, _)| c as usize).unwrap_or(80).max(20)
    }

    /// Clears what was drawn, leaving the cursor where it started.
    fn clear(&mut self, out: &mut impl Write) -> Result<()> {
        if self.cursor_row > 0 {
            queue!(out, MoveUp(self.cursor_row as u16))?;
        }
        queue!(out, MoveToColumn(0), Clear(ClearType::FromCursorDown))?;
        self.drawn = 0;
        self.cursor_row = 0;
        Ok(())
    }

    fn print(out: &mut impl Write, line: &Line) -> Result<()> {
        for (text, tone) in &line.0 {
            match tone {
                Tone::Plain => queue!(out, Print(text))?,
                Tone::Bold => queue!(out, SetAttribute(Attribute::Bold), Print(text), SetAttribute(Attribute::Reset))?,
                Tone::Dim => queue!(out, SetForegroundColor(Color::DarkGrey), Print(text), ResetColor)?,
                Tone::Accent => queue!(out, SetForegroundColor(Color::Cyan), Print(text), ResetColor)?,
                Tone::Good => queue!(out, SetForegroundColor(Color::Green), Print(text), ResetColor)?,
                Tone::Bad => queue!(out, SetForegroundColor(Color::Red), Print(text), ResetColor)?,
                Tone::Note => queue!(out, SetForegroundColor(Color::Yellow), Print(text), ResetColor)?,
            }
        }
        Ok(())
    }

    fn draw(&mut self, view: &View) -> Result<()> {
        let mut out = stdout();
        self.clear(&mut out)?;
        let cols = Self::cols();
        let mut starts = Vec::with_capacity(view.lines.len());
        let mut total = 0;
        for (i, line) in view.lines.iter().enumerate() {
            if i > 0 {
                queue!(out, Print("\r\n"))?;
            }
            starts.push(total);
            Self::print(&mut out, line)?;
            total += rows(line, cols);
        }
        // The cursor sits after the last line's text; move it to the text cursor, or hide it.
        let end_row = total.saturating_sub(1);
        match view.cursor {
            Some((line, col)) => {
                let row = starts.get(line).copied().unwrap_or(0) + col / cols;
                queue!(out, Show)?;
                if end_row > row {
                    queue!(out, MoveUp((end_row - row) as u16))?;
                }
                queue!(out, MoveToColumn((col % cols) as u16))?;
                self.cursor_row = row;
            }
            None => {
                queue!(out, Hide)?;
                self.cursor_row = end_row;
            }
        }
        self.drawn = total;
        out.flush()?;
        Ok(())
    }

    /// Runs a prompt until it finishes or goes back. Done leaves one line with the answer; back
    /// leaves nothing, so the question before is asked again right here.
    pub fn run<W: Prompt>(&mut self, w: &mut W, message: &str) -> Result<Option<W::Out>> {
        let raw = Raw::on()?;
        self.draw(&w.view())?;
        loop {
            let TermEvent::Key(k) = event::read()? else {
                self.draw(&w.view())?;
                continue;
            };
            if k.kind != KeyEventKind::Press {
                continue;
            }
            if k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                self.clear(&mut stdout())?;
                drop(raw);
                return Err(anyhow!("stopped: the stages you saved are kept, run groundwork init to continue"));
            }
            let Some(key) = key(k) else { continue };
            match w.key(key) {
                Event::Stay => self.draw(&w.view())?,
                Event::Back => {
                    let mut out = stdout();
                    self.clear(&mut out)?;
                    out.flush()?;
                    return Ok(None);
                }
                Event::Done(value) => {
                    let mut out = stdout();
                    self.clear(&mut out)?;
                    let line = Line(vec![
                        ("✔ ".into(), Tone::Good),
                        (format!("{message} "), Tone::Plain),
                        (w.shown(&value), Tone::Accent),
                    ]);
                    Self::print(&mut out, &line)?;
                    queue!(out, Print("\r\n"))?;
                    out.flush()?;
                    return Ok(Some(value));
                }
            }
        }
    }
}
