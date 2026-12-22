//! Prompts: the terminal, or none at all when an answers file gives every answer.

mod screen;
pub mod widgets;

use anyhow::{Result, bail};
use groundwork_contracts::{Check, Prompter, Review, Step};
use groundwork_domain::stage::{Choice, Question};

use screen::Screen;
use widgets::{Checklist, ReviewList, Select, TextBox, YesNo};

fn step<T>(answer: Option<T>) -> Step<T> {
    answer.map_or(Step::Back, Step::Answer)
}

pub struct Terminal {
    screen: Screen,
}

impl Terminal {
    pub fn new() -> Terminal {
        Terminal { screen: Screen::new() }
    }
}

impl Default for Terminal {
    fn default() -> Self {
        Terminal::new()
    }
}

impl Prompter for Terminal {
    fn select(
        &mut self,
        q: &Question,
        choices: &[Choice],
        current: Option<usize>,
        can_go_back: bool,
    ) -> Result<Step<String>> {
        let mut w = Select::new(q, choices, current, can_go_back);
        Ok(step(self.screen.run(&mut w, &q.message)?.map(|i| choices[i].value.clone())))
    }

    fn checklist(
        &mut self,
        q: &Question,
        choices: &[Choice],
        checked: &[usize],
        extras: &[String],
        line: Check<str>,
        all: Check<[String]>,
        can_go_back: bool,
    ) -> Result<Step<Vec<String>>> {
        let mut w = Checklist::new(q, choices, checked, extras, line, all, can_go_back);
        Ok(step(self.screen.run(&mut w, &q.message)?))
    }

    fn text(
        &mut self,
        q: &Question,
        initial: Option<&str>,
        check: Check<str>,
        can_go_back: bool,
    ) -> Result<Step<String>> {
        let mut w = TextBox::new(q, initial, check, can_go_back);
        Ok(step(self.screen.run(&mut w, &q.message)?))
    }

    fn yes_no(&mut self, q: &Question, current: bool, can_go_back: bool) -> Result<Step<bool>> {
        let mut w = YesNo::new(q, current, can_go_back);
        Ok(step(self.screen.run(&mut w, &q.message)?))
    }

    fn confirm(&mut self, message: &str, default: bool) -> Result<bool> {
        let q = Question { id: "confirm".into(), message: message.into(), ..Default::default() };
        let mut w = YesNo::new(&q, default, false);
        Ok(self.screen.run(&mut w, message)?.unwrap_or(default))
    }

    fn review(&mut self, heading: &str, rows: &[(String, String)]) -> Result<Review> {
        let mut w = ReviewList::new(heading, rows);
        Ok(self.screen.run(&mut w, heading)?.unwrap_or(Review::Save))
    }

    fn say(&mut self, text: &str) {
        println!("{text}");
    }
}

/// For `--answers`: every stage is answered by the file, so being asked anything is an error.
/// Yes-or-no questions take their default, and every stage is saved at its review.
pub struct Unattended {
    pub quiet: bool,
}

impl Prompter for Unattended {
    fn select(&mut self, q: &Question, _: &[Choice], _: Option<usize>, _: bool) -> Result<Step<String>> {
        bail!("the answers file doesn't answer \"{}\" ({})", q.message, q.id)
    }

    fn checklist(
        &mut self,
        q: &Question,
        _: &[Choice],
        _: &[usize],
        _: &[String],
        _: Check<str>,
        _: Check<[String]>,
        _: bool,
    ) -> Result<Step<Vec<String>>> {
        bail!("the answers file doesn't answer \"{}\" ({})", q.message, q.id)
    }

    fn text(&mut self, q: &Question, _: Option<&str>, _: Check<str>, _: bool) -> Result<Step<String>> {
        bail!("the answers file doesn't answer \"{}\" ({})", q.message, q.id)
    }

    fn yes_no(&mut self, _: &Question, current: bool, _: bool) -> Result<Step<bool>> {
        Ok(Step::Answer(current))
    }

    fn confirm(&mut self, _: &str, default: bool) -> Result<bool> {
        Ok(default)
    }

    fn review(&mut self, _: &str, _: &[(String, String)]) -> Result<Review> {
        Ok(Review::Save)
    }

    fn say(&mut self, text: &str) {
        if !self.quiet {
            println!("{text}");
        }
    }
}
