//! Prompts: the terminal (inquire), or none at all when an answers file gives every answer.

use anyhow::{Result, anyhow, bail};
use groundwork_contracts::Prompter;
use groundwork_domain::stage::{Choice, Question};
use inquire::{Confirm, InquireError, MultiSelect, Select, Text};

/// Choices shown by their label, answered by their value.
#[derive(Clone)]
struct Shown(Choice);

impl std::fmt::Display for Shown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.label)
    }
}

fn cancelled(e: InquireError) -> anyhow::Error {
    match e {
        InquireError::OperationCanceled | InquireError::OperationInterrupted => {
            anyhow!("stopped: your answers so far are saved, run groundwork init to continue")
        }
        InquireError::NotTTY => anyhow!("there's no terminal to ask in: give the answers with --answers <file>"),
        other => anyhow!(other),
    }
}

pub struct Terminal;

impl Prompter for Terminal {
    fn select(&mut self, q: &Question, choices: &[Choice], default: Option<usize>) -> Result<String> {
        let options: Vec<Shown> = choices.iter().cloned().map(Shown).collect();
        let mut prompt = Select::new(&q.message, options).with_starting_cursor(default.unwrap_or(0));
        if let Some(help) = &q.help {
            prompt = prompt.with_help_message(help);
        }
        Ok(prompt.prompt().map_err(cancelled)?.0.value)
    }

    fn multiselect(&mut self, q: &Question, choices: &[Choice], defaults: &[usize]) -> Result<Vec<String>> {
        let options: Vec<Shown> = choices.iter().cloned().map(Shown).collect();
        let mut prompt = MultiSelect::new(&q.message, options).with_default(defaults);
        if let Some(help) = &q.help {
            prompt = prompt.with_help_message(help);
        }
        Ok(prompt.prompt().map_err(cancelled)?.into_iter().map(|s| s.0.value).collect())
    }

    fn text(
        &mut self,
        q: &Question,
        default: Option<&str>,
        validate: &dyn Fn(&str) -> Option<String>,
    ) -> Result<String> {
        // inquire's validators must be 'static and Clone, so the check runs here, asking again on a problem.
        loop {
            let mut prompt = Text::new(&q.message);
            if let Some(d) = default.filter(|d| !d.is_empty()) {
                prompt = prompt.with_default(d);
            }
            if let Some(help) = &q.help {
                prompt = prompt.with_help_message(help);
            }
            let answer = prompt.prompt().map_err(cancelled)?;
            match validate(&answer) {
                None => return Ok(answer),
                Some(problem) => println!("  {problem}"),
            }
        }
    }

    fn confirm(&mut self, message: &str, default: bool) -> Result<bool> {
        Confirm::new(message).with_default(default).prompt().map_err(cancelled)
    }

    fn list(&mut self, q: &Question, defaults: &[String]) -> Result<Vec<String>> {
        println!("{}", q.message);
        let help = q.help.clone().unwrap_or_else(|| "One per line. An empty line finishes the list.".into());
        println!("  {help}");
        let mut items = Vec::new();
        loop {
            let n = items.len();
            let mut prompt = Text::new("  ·");
            if let Some(d) = defaults.get(n) {
                prompt = prompt.with_default(d);
            }
            let line = prompt.prompt().map_err(cancelled)?;
            if line.trim().is_empty() {
                break;
            }
            items.push(line.trim().to_string());
        }
        Ok(items)
    }

    fn say(&mut self, text: &str) {
        println!("{text}");
    }
}

/// For `--answers`: every stage is answered by the file, so being asked anything is an error.
/// Gates and yes/no questions take their default.
pub struct Unattended {
    pub quiet: bool,
}

impl Prompter for Unattended {
    fn select(&mut self, q: &Question, _: &[Choice], _: Option<usize>) -> Result<String> {
        bail!("the answers file doesn't answer \"{}\" ({})", q.message, q.id)
    }

    fn multiselect(&mut self, q: &Question, _: &[Choice], _: &[usize]) -> Result<Vec<String>> {
        bail!("the answers file doesn't answer \"{}\" ({})", q.message, q.id)
    }

    fn text(&mut self, q: &Question, _: Option<&str>, _: &dyn Fn(&str) -> Option<String>) -> Result<String> {
        bail!("the answers file doesn't answer \"{}\" ({})", q.message, q.id)
    }

    fn confirm(&mut self, _: &str, default: bool) -> Result<bool> {
        Ok(default)
    }

    fn list(&mut self, q: &Question, _: &[String]) -> Result<Vec<String>> {
        bail!("the answers file doesn't answer \"{}\" ({})", q.message, q.id)
    }

    fn say(&mut self, text: &str) {
        if !self.quiet {
            println!("{text}");
        }
    }
}
