//! The prompts as state machines: a key goes in, the prompt stays, finishes or goes back, and its
//! view is a list of lines. No terminal here, so every key rule is tested.
//!
//! The keys are the same everywhere: ↑↓ move through a question's options, → or Enter goes on,
//! ← or Esc goes back to the question before, and `?` shows why the question is asked, with an
//! example. In a text, ← and → move through the text first.

use groundwork_contracts::{Check, Review};
use groundwork_domain::stage::{Choice, Question};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Esc,
    Tab,
}

/// What a key did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event<T> {
    Stay,
    Done(T),
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Bold,
    Dim,
    Accent,
    Good,
    Bad,
    Note,
}

/// One line on screen, in pieces of one tone each.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Line(pub Vec<(String, Tone)>);

impl Line {
    fn of(text: impl Into<String>, tone: Tone) -> Line {
        Line(vec![(text.into(), tone)])
    }
    fn and(mut self, text: impl Into<String>, tone: Tone) -> Line {
        self.0.push((text.into(), tone));
        self
    }
    /// Its width in characters, without styling.
    pub fn width(&self) -> usize {
        self.0.iter().map(|(t, _)| t.chars().count()).sum()
    }
    pub fn text(&self) -> String {
        self.0.iter().map(|(t, _)| t.as_str()).collect()
    }
}

/// What a prompt shows, and where the text cursor is (line, column), when it has one.
#[derive(Debug, Clone, Default)]
pub struct View {
    pub lines: Vec<Line>,
    pub cursor: Option<(usize, usize)>,
}

/// A prompt: keys in, a view out, and its answer as one short line once it's done.
pub trait Prompt {
    type Out;
    fn key(&mut self, key: Key) -> Event<Self::Out>;
    fn view(&self) -> View;
    fn shown(&self, out: &Self::Out) -> String;
}

/// How many options are shown at once; the list scrolls with the cursor.
const WINDOW: usize = 12;

/// The parts every prompt shares: the question, its help line, the problem, the explanation.
struct Frame<'a> {
    q: &'a Question,
    error: Option<String>,
    help: bool,
    can_go_back: bool,
}

impl Frame<'_> {
    fn top(&self) -> Vec<Line> {
        let mut lines = vec![Line::of("? ", Tone::Accent).and(&self.q.message, Tone::Bold)];
        if let Some(help) = &self.q.help {
            lines.push(Line::of(format!("  {help}"), Tone::Dim));
        }
        lines
    }

    fn bottom(&self, keys: &str) -> Vec<Line> {
        let mut lines = Vec::new();
        if let Some(e) = &self.error {
            lines.push(Line::of(format!("  ✗ {e}"), Tone::Bad));
        }
        if self.help {
            match (&self.q.explain, &self.q.example) {
                (None, None) => lines.push(Line::of("  No explanation for this question yet.", Tone::Note)),
                (why, example) => {
                    if let Some(why) = why {
                        lines.push(Line::of("  Why: ", Tone::Note).and(why, Tone::Plain));
                    }
                    if let Some(example) = example {
                        lines.push(Line::of("  For example: ", Tone::Note).and(example, Tone::Plain));
                    }
                }
            }
        }
        let back = if self.can_go_back { " · ← back" } else { "" };
        lines.push(Line::of(format!("  {keys}{back} · ? explain"), Tone::Dim));
        lines
    }

    fn toggle_help(&mut self) -> Event<()> {
        self.help = !self.help;
        Event::Stay
    }
}

/// The rows shown out of `total`, so the cursor stays visible.
fn window(total: usize, cursor: usize) -> std::ops::Range<usize> {
    if total <= WINDOW {
        return 0..total;
    }
    let start = cursor.saturating_sub(WINDOW / 2).min(total - WINDOW);
    start..start + WINDOW
}

pub struct TextBox<'a> {
    frame: Frame<'a>,
    text: Vec<char>,
    at: usize,
    check: Check<'a, str>,
}

impl<'a> TextBox<'a> {
    pub fn new(q: &'a Question, initial: Option<&str>, check: Check<'a, str>, can_go_back: bool) -> TextBox<'a> {
        let text: Vec<char> = initial.unwrap_or("").chars().collect();
        let at = text.len();
        TextBox { frame: Frame { q, error: None, help: false, can_go_back }, text, at, check }
    }

    pub fn key(&mut self, key: Key) -> Event<String> {
        match key {
            Key::Char('?') if self.text.is_empty() => self.frame.toggle_help().map(),
            Key::Char(c) => {
                self.text.insert(self.at, c);
                self.at += 1;
                self.frame.error = None;
                Event::Stay
            }
            Key::Backspace if self.at > 0 => {
                self.at -= 1;
                self.text.remove(self.at);
                Event::Stay
            }
            Key::Delete if self.at < self.text.len() => {
                self.text.remove(self.at);
                Event::Stay
            }
            Key::Left if self.at > 0 => {
                self.at -= 1;
                Event::Stay
            }
            Key::Left | Key::Esc if self.frame.can_go_back => Event::Back,
            Key::Right if self.at < self.text.len() => {
                self.at += 1;
                Event::Stay
            }
            Key::Home => {
                self.at = 0;
                Event::Stay
            }
            Key::End => {
                self.at = self.text.len();
                Event::Stay
            }
            Key::Enter | Key::Right => {
                let text: String = self.text.iter().collect();
                if text.trim() == "?" {
                    self.text.clear();
                    self.at = 0;
                    return self.frame.toggle_help().map();
                }
                match (self.check)(&text) {
                    Some(problem) => {
                        self.frame.error = Some(problem);
                        Event::Stay
                    }
                    None => Event::Done(text.trim().to_string()),
                }
            }
            _ => Event::Stay,
        }
    }

    pub fn view(&self) -> View {
        let mut lines = self.frame.top();
        let row = lines.len();
        let text: String = self.text.iter().collect();
        lines.push(Line::of("  › ", Tone::Accent).and(text, Tone::Plain));
        lines.extend(self.frame.bottom("enter or → next"));
        View { lines, cursor: Some((row, 4 + self.at)) }
    }
}

pub struct Select<'a> {
    frame: Frame<'a>,
    choices: &'a [Choice],
    at: usize,
}

impl<'a> Select<'a> {
    pub fn new(q: &'a Question, choices: &'a [Choice], current: Option<usize>, can_go_back: bool) -> Select<'a> {
        let at = current.filter(|&i| i < choices.len()).unwrap_or(0);
        Select { frame: Frame { q, error: None, help: false, can_go_back }, choices, at }
    }

    pub fn key(&mut self, key: Key) -> Event<usize> {
        let n = self.choices.len();
        match key {
            Key::Up => {
                self.at = (self.at + n - 1) % n;
                Event::Stay
            }
            Key::Down | Key::Tab => {
                self.at = (self.at + 1) % n;
                Event::Stay
            }
            Key::Home => {
                self.at = 0;
                Event::Stay
            }
            Key::End => {
                self.at = n - 1;
                Event::Stay
            }
            Key::Char(d @ '1'..='9') if (d as usize - '1' as usize) < n => {
                self.at = d as usize - '1' as usize;
                Event::Stay
            }
            Key::Char('?') => self.frame.toggle_help().map(),
            Key::Enter | Key::Right => Event::Done(self.at),
            Key::Left | Key::Esc if self.frame.can_go_back => Event::Back,
            _ => Event::Stay,
        }
    }

    pub fn view(&self) -> View {
        let mut lines = self.frame.top();
        for i in window(self.choices.len(), self.at) {
            let label = &self.choices[i].label;
            lines.push(if i == self.at {
                Line::of("  ❯ ", Tone::Accent).and(label, Tone::Accent)
            } else {
                Line::of(format!("    {label}"), Tone::Plain)
            });
        }
        lines.extend(self.frame.bottom("↑↓ choose · enter or → next"));
        View { lines, cursor: None }
    }
}

/// A row of a checklist: one of the options, or a line you added.
struct Row {
    value: String,
    label: String,
    checked: bool,
    yours: bool,
}

pub struct Checklist<'a> {
    frame: Frame<'a>,
    rows: Vec<Row>,
    /// On `rows.len()`: the line where you type your own.
    at: usize,
    typed: String,
    extras: bool,
    line: Check<'a, str>,
    all: Check<'a, [String]>,
}

impl<'a> Checklist<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        q: &'a Question,
        choices: &[Choice],
        checked: &[usize],
        extras: &[String],
        line: Check<'a, str>,
        all: Check<'a, [String]>,
        can_go_back: bool,
    ) -> Checklist<'a> {
        let mut rows: Vec<Row> = choices
            .iter()
            .enumerate()
            .map(|(i, c)| Row {
                value: c.value.clone(),
                label: c.label.clone(),
                checked: checked.contains(&i),
                yours: false,
            })
            .collect();
        rows.extend(extras.iter().map(|e| Row { value: e.clone(), label: e.clone(), checked: true, yours: true }));
        // With nothing to choose from, you start on the line where you type.
        let at = if rows.is_empty() || choices.is_empty() { rows.len() } else { 0 };
        Checklist {
            frame: Frame { q, error: None, help: false, can_go_back },
            rows,
            at,
            typed: String::new(),
            extras: q.extras,
            line,
            all,
        }
    }

    fn last(&self) -> usize {
        if self.extras { self.rows.len() } else { self.rows.len().saturating_sub(1) }
    }

    fn on_typing_line(&self) -> bool {
        self.extras && self.at == self.rows.len()
    }

    fn finish(&mut self) -> Event<Vec<String>> {
        let chosen: Vec<String> = self.rows.iter().filter(|r| r.checked).map(|r| r.value.clone()).collect();
        match (self.all)(&chosen) {
            Some(problem) => {
                self.frame.error = Some(problem);
                Event::Stay
            }
            None => Event::Done(chosen),
        }
    }

    pub fn key(&mut self, key: Key) -> Event<Vec<String>> {
        match key {
            Key::Up => {
                self.at = if self.at == 0 { self.last() } else { self.at - 1 };
                Event::Stay
            }
            Key::Down | Key::Tab => {
                self.at = if self.at >= self.last() { 0 } else { self.at + 1 };
                Event::Stay
            }
            Key::Char(' ') if !self.on_typing_line() => {
                if let Some(row) = self.rows.get_mut(self.at) {
                    row.checked = !row.checked;
                    self.frame.error = None;
                }
                Event::Stay
            }
            Key::Char('?') if self.typed.is_empty() => self.frame.toggle_help().map(),
            Key::Char(c) if self.extras => {
                self.at = self.rows.len();
                self.typed.push(c);
                self.frame.error = None;
                Event::Stay
            }
            Key::Backspace if !self.typed.is_empty() => {
                self.typed.pop();
                Event::Stay
            }
            Key::Delete if self.rows.get(self.at).is_some_and(|r| r.yours) => {
                self.rows.remove(self.at);
                Event::Stay
            }
            Key::Enter if !self.typed.trim().is_empty() => {
                let text = self.typed.trim().to_string();
                if let Some(problem) = (self.line)(&text) {
                    self.frame.error = Some(problem);
                    return Event::Stay;
                }
                if !self.rows.iter().any(|r| r.value == text) {
                    self.rows.push(Row { value: text.clone(), label: text, checked: true, yours: true });
                }
                self.typed.clear();
                self.at = self.rows.len();
                self.frame.error = None;
                Event::Stay
            }
            Key::Enter => self.finish(),
            Key::Right if self.typed.is_empty() => self.finish(),
            Key::Left | Key::Esc if self.typed.is_empty() && self.frame.can_go_back => Event::Back,
            _ => Event::Stay,
        }
    }

    pub fn view(&self) -> View {
        let mut lines = self.frame.top();
        let total = self.rows.len() + usize::from(self.extras);
        let mut cursor = None;
        for i in window(total, self.at) {
            let pointer = if i == self.at { "  ❯ " } else { "    " };
            let tone = if i == self.at { Tone::Accent } else { Tone::Plain };
            match self.rows.get(i) {
                Some(row) => {
                    let mark = if row.checked { "[x] " } else { "[ ] " };
                    lines.push(Line::of(pointer, Tone::Accent).and(mark, tone).and(&row.label, tone));
                }
                None => {
                    if i == self.at {
                        cursor = Some((lines.len(), 6 + self.typed.chars().count()));
                    }
                    let line = Line::of(pointer, Tone::Accent).and("+ ", Tone::Accent);
                    lines.push(if self.typed.is_empty() {
                        let hint =
                            if self.rows.is_empty() { "type a line, then enter" } else { "type to add your own" };
                        line.and(hint, Tone::Dim)
                    } else {
                        line.and(&self.typed, Tone::Plain)
                    });
                }
            }
        }
        let keys = if self.extras {
            "↑↓ move · space checks · type and enter adds a line · enter on an empty line or → next"
        } else {
            "↑↓ move · space checks · enter or → next"
        };
        lines.extend(self.frame.bottom(keys));
        View { lines, cursor }
    }
}

pub struct YesNo<'a> {
    frame: Frame<'a>,
    yes: bool,
}

impl<'a> YesNo<'a> {
    pub fn new(q: &'a Question, current: bool, can_go_back: bool) -> YesNo<'a> {
        YesNo { frame: Frame { q, error: None, help: false, can_go_back }, yes: current }
    }

    pub fn key(&mut self, key: Key) -> Event<bool> {
        match key {
            Key::Up | Key::Down | Key::Tab => {
                self.yes = !self.yes;
                Event::Stay
            }
            Key::Char('y' | 'Y') => Event::Done(true),
            Key::Char('n' | 'N') => Event::Done(false),
            Key::Char('?') => self.frame.toggle_help().map(),
            Key::Enter | Key::Right => Event::Done(self.yes),
            Key::Left | Key::Esc if self.frame.can_go_back => Event::Back,
            _ => Event::Stay,
        }
    }

    pub fn view(&self) -> View {
        let mut lines = self.frame.top();
        let (yes, no) = if self.yes { (Tone::Accent, Tone::Dim) } else { (Tone::Dim, Tone::Accent) };
        let mark = |on: bool| if on { "● " } else { "○ " };
        lines.push(
            Line::of("    ", Tone::Plain)
                .and(mark(self.yes), yes)
                .and("Yes", yes)
                .and("    ", Tone::Plain)
                .and(mark(!self.yes), no)
                .and("No", no),
        );
        lines.extend(self.frame.bottom("↑↓ or y/n choose · enter or → next"));
        View { lines, cursor: None }
    }
}

/// The end of a stage: save, change one answer, or stop.
pub struct ReviewList<'a> {
    heading: &'a str,
    rows: &'a [(String, String)],
    /// 0 is Save; 1..=rows is a change; the last is Stop.
    at: usize,
}

impl<'a> ReviewList<'a> {
    pub fn new(heading: &'a str, rows: &'a [(String, String)]) -> ReviewList<'a> {
        ReviewList { heading, rows, at: 0 }
    }

    pub fn key(&mut self, key: Key) -> Event<Review> {
        let n = self.rows.len() + 2;
        match key {
            Key::Up => {
                self.at = (self.at + n - 1) % n;
                Event::Stay
            }
            Key::Down | Key::Tab => {
                self.at = (self.at + 1) % n;
                Event::Stay
            }
            Key::Enter | Key::Right => Event::Done(match self.at {
                0 => Review::Save,
                i if i == n - 1 => Review::Stop,
                i => Review::Change(i - 1),
            }),
            // ← changes the last answer, the way it goes back everywhere else.
            Key::Left | Key::Esc if !self.rows.is_empty() => Event::Done(Review::Change(self.rows.len() - 1)),
            _ => Event::Stay,
        }
    }

    pub fn view(&self) -> View {
        let mut lines = vec![
            Line::of("? ", Tone::Accent).and(self.heading, Tone::Bold),
            Line::of("  Your answers. Choose one to change it, or save the stage.", Tone::Dim),
        ];
        let n = self.rows.len() + 2;
        let pick = |i: usize| if i == self.at { ("  ❯ ", Tone::Accent) } else { ("    ", Tone::Plain) };
        for i in window(n, self.at) {
            let (pointer, tone) = pick(i);
            let line = Line::of(pointer, Tone::Accent);
            lines.push(match i {
                0 => line.and("✔ Yes, save this stage and go on", if i == self.at { Tone::Good } else { tone }),
                i if i == n - 1 => line.and("Stop here: keep these answers and continue later", tone),
                i => {
                    let (question, answer) = &self.rows[i - 1];
                    line.and(format!("{question}  "), tone).and(answer, Tone::Dim)
                }
            });
        }
        lines.push(Line::of("  ↑↓ choose · enter or → select · ← change the last answer", Tone::Dim));
        View { lines, cursor: None }
    }
}

impl Prompt for TextBox<'_> {
    type Out = String;
    fn key(&mut self, key: Key) -> Event<String> {
        TextBox::key(self, key)
    }
    fn view(&self) -> View {
        TextBox::view(self)
    }
    fn shown(&self, out: &String) -> String {
        out.clone()
    }
}

impl Prompt for Select<'_> {
    type Out = usize;
    fn key(&mut self, key: Key) -> Event<usize> {
        Select::key(self, key)
    }
    fn view(&self) -> View {
        Select::view(self)
    }
    fn shown(&self, out: &usize) -> String {
        self.choices[*out].label.clone()
    }
}

impl Prompt for Checklist<'_> {
    type Out = Vec<String>;
    fn key(&mut self, key: Key) -> Event<Vec<String>> {
        Checklist::key(self, key)
    }
    fn view(&self) -> View {
        Checklist::view(self)
    }
    fn shown(&self, out: &Vec<String>) -> String {
        let names: Vec<String> = out
            .iter()
            .map(|v| {
                // An option's name without its "(…% match)" or explanation.
                let label = self.rows.iter().find(|r| &r.value == v).map_or(v.as_str(), |r| r.value.as_str());
                label.to_string()
            })
            .collect();
        if names.is_empty() { "(none)".into() } else { names.join("; ") }
    }
}

impl Prompt for YesNo<'_> {
    type Out = bool;
    fn key(&mut self, key: Key) -> Event<bool> {
        YesNo::key(self, key)
    }
    fn view(&self) -> View {
        YesNo::view(self)
    }
    fn shown(&self, out: &bool) -> String {
        if *out { "Yes".into() } else { "No".into() }
    }
}

impl Prompt for ReviewList<'_> {
    type Out = Review;
    fn key(&mut self, key: Key) -> Event<Review> {
        ReviewList::key(self, key)
    }
    fn view(&self) -> View {
        ReviewList::view(self)
    }
    fn shown(&self, out: &Review) -> String {
        match out {
            Review::Save => "saved".into(),
            Review::Stop => "stopped here".into(),
            Review::Change(i) => format!("change \"{}\"", self.rows[*i].0),
        }
    }
}

impl Event<()> {
    /// The help toggled: the prompt stays, whatever it returns.
    fn map<T>(self) -> Event<T> {
        Event::Stay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q() -> Question {
        Question {
            id: "q".into(),
            message: "Is there a deadline?".into(),
            explain: Some("A deadline shrinks the MVP.".into()),
            example: Some("2027-02-28".into()),
            ..Default::default()
        }
    }

    fn type_in<T>(key: &mut impl FnMut(Key) -> Event<T>, text: &str) {
        for c in text.chars() {
            key(Key::Char(c));
        }
    }

    #[test]
    fn a_text_moves_its_cursor_before_going_back() {
        let q = q();
        let ok = |_: &str| None;
        let mut t = TextBox::new(&q, Some("ab"), &ok, true);
        assert_eq!(t.key(Key::Left), Event::Stay);
        assert_eq!(t.key(Key::Left), Event::Stay);
        assert_eq!(t.key(Key::Left), Event::Back);
        assert_eq!(t.key(Key::End), Event::Stay);
        assert_eq!(t.key(Key::Right), Event::Done("ab".into()));
    }

    #[test]
    fn a_text_refuses_what_its_check_refuses_and_explains_on_a_question_mark() {
        let q = q();
        let date = |s: &str| (!groundwork_domain::text::is_date(s)).then(|| "write it as YYYY-MM-DD".to_string());
        let mut t = TextBox::new(&q, None, &date, false);
        assert_eq!(t.key(Key::Char('?')), Event::Stay);
        assert!(t.view().lines.iter().any(|l| l.text().contains("shrinks the MVP")));
        type_in(&mut |k| t.key(k), "no");
        assert_eq!(t.key(Key::Enter), Event::Stay);
        assert!(t.view().lines.iter().any(|l| l.text().contains("YYYY-MM-DD")));
        for _ in 0..2 {
            t.key(Key::Backspace);
        }
        type_in(&mut |k| t.key(k), "2027-02-28");
        assert_eq!(t.key(Key::Enter), Event::Done("2027-02-28".into()));
        // There's no question before the first one.
        assert_eq!(TextBox::new(&q, None, &date, false).key(Key::Esc), Event::Stay);
    }

    #[test]
    fn a_select_moves_with_the_arrows() {
        let q = q();
        let choices: Vec<Choice> =
            ["a", "b", "c"].iter().map(|v| Choice { value: v.to_string(), label: v.to_uppercase() }).collect();
        let mut s = Select::new(&q, &choices, Some(1), true);
        s.key(Key::Down);
        assert_eq!(s.key(Key::Right), Event::Done(2));
        s.key(Key::Down);
        assert_eq!(s.key(Key::Enter), Event::Done(0));
        assert_eq!(s.key(Key::Left), Event::Back);
    }

    #[test]
    fn a_checklist_adds_a_new_line_after_each_one_you_type() {
        let mut q = q();
        q.extras = true;
        let choices = vec![Choice { value: "pwa".into(), label: "PWA".into() }];
        let line = |l: &str| groundwork_domain::text::verb_problem(l);
        let all = |all: &[String]| all.is_empty().then(|| "choose at least one".to_string());
        let mut c = Checklist::new(&q, &choices, &[0], &[], &line, &all, true);
        c.key(Key::Char(' ')); // unchecks PWA
        assert_eq!(c.key(Key::Enter), Event::Stay); // nothing chosen: refused
        type_in(&mut |k| c.key(k), "the booking");
        assert_eq!(c.key(Key::Enter), Event::Stay); // not a verb: refused
        for _ in 0.."the booking".len() {
            c.key(Key::Backspace);
        }
        type_in(&mut |k| c.key(k), "books a time");
        assert_eq!(c.key(Key::Enter), Event::Stay); // added, and a new empty line
        assert_eq!(c.key(Key::Enter), Event::Done(vec!["books a time".into()]));
    }

    #[test]
    fn yes_or_no_and_the_review() {
        let q = q();
        let mut y = YesNo::new(&q, false, true);
        y.key(Key::Down);
        assert_eq!(y.key(Key::Right), Event::Done(true));
        assert_eq!(y.key(Key::Char('n')), Event::Done(false));

        let rows = vec![("Owner".to_string(), "me".to_string()), ("Deadline".to_string(), "none".to_string())];
        let mut r = ReviewList::new("Ready?", &rows);
        assert_eq!(r.key(Key::Enter), Event::Done(Review::Save));
        r.key(Key::Down);
        r.key(Key::Down);
        assert_eq!(r.key(Key::Enter), Event::Done(Review::Change(1)));
        r.key(Key::Down);
        assert_eq!(r.key(Key::Enter), Event::Done(Review::Stop));
        assert_eq!(r.key(Key::Left), Event::Done(Review::Change(1)));
    }
}
