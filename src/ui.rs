//! Konsola procesu (ratatui), wspólna dla wszystkich pięciu ról.

use std::collections::VecDeque;
use std::io;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::client::{Command, MAX_MESSAGE};

const LOG_LIMIT: usize = 500;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Info,
    Key,
    Forward,
    Back,
    Error,
}

impl Kind {
    fn color(self) -> Color {
        match self {
            Kind::Info => Color::Gray,
            Kind::Key => Color::Magenta,
            Kind::Forward => Color::Green,
            Kind::Back => Color::Cyan,
            Kind::Error => Color::Red,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Dir {
    Forward,
    Back,
}

/// Jeden etap przetwarzania komórki: szyfrogram albo tekst jawny.
pub struct Stage {
    label: String,
    text: String,
    plain: bool,
}

impl Stage {
    pub fn hex(label: impl Into<String>, bytes: &[u8]) -> Self {
        let hex: Vec<_> = bytes.iter().take(64).map(|b| format!("{b:02x}")).collect();
        Self { label: label.into(), text: hex.join(" "), plain: false }
    }

    pub fn plain(label: impl Into<String>, text: impl Into<String>) -> Self {
        Self { label: label.into(), text: text.into(), plain: true }
    }
}

pub enum Update {
    Log(Kind, String),
    Fact(&'static str, String),
    Cell(Dir, Vec<Stage>),
}

/// Uchwyt, przez który wątki sieciowe zgłaszają zdarzenia do ekranu.
#[derive(Clone)]
pub struct Console(pub Sender<Update>);

impl Console {
    pub fn log(&self, kind: Kind, text: impl Into<String>) {
        let _ = self.0.send(Update::Log(kind, text.into()));
    }
    pub fn fact(&self, name: &'static str, value: impl Into<String>) {
        let _ = self.0.send(Update::Fact(name, value.into()));
    }
    pub fn cell(&self, dir: Dir, stages: Vec<Stage>) {
        let _ = self.0.send(Update::Cell(dir, stages));
    }
}

const PATH: [&str; 5] = ["Klient", "Węzeł 1", "Węzeł 2", "Węzeł 3", "Serwer"];

pub struct View {
    /// Miejsce tego procesu na ścieżce z `PATH`.
    position: usize,
    title: &'static str,
    color: Color,
    facts: Vec<(&'static str, String)>,
    forward: Vec<Stage>,
    back: Vec<Stage>,
    /// Ile wierszy zajmuje najdłuższy zestaw etapów tej roli.
    stage_rows: u16,
    log: VecDeque<(String, Kind, String)>,
    input: Option<String>,
}

impl View {
    pub fn new(position: usize, title: &'static str, color: Color, stage_rows: u16, has_input: bool) -> Self {
        Self {
            position,
            title,
            color,
            facts: vec![],
            forward: vec![],
            back: vec![],
            stage_rows,
            log: VecDeque::new(),
            input: has_input.then(String::new),
        }
    }

    pub fn apply(&mut self, update: Update) {
        match update {
            Update::Log(kind, text) => {
                if self.log.len() == LOG_LIMIT {
                    self.log.pop_front();
                }
                self.log.push_back((clock(), kind, text));
            }
            Update::Fact(name, value) => match self.facts.iter_mut().find(|f| f.0 == name) {
                Some(fact) => fact.1 = value,
                None => self.facts.push((name, value)),
            },
            Update::Cell(Dir::Forward, stages) => self.forward = stages,
            Update::Cell(Dir::Back, stages) => self.back = stages,
        }
    }

    pub fn draw(&self, frame: &mut Frame) {
        let [facts, forward, back, log, input, help] = Layout::vertical([
            Constraint::Length(self.facts.len() as u16 + 3),
            Constraint::Length(self.stage_rows + 2),
            Constraint::Length(self.stage_rows + 2),
            Constraint::Min(3),
            Constraint::Length(if self.input.is_some() { 3 } else { 0 }),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let mut lines = vec![self.path()];
        lines.extend(
            self.facts
                .iter()
                .map(|(n, v)| Line::from(vec![format!("{n:<17}").dark_gray(), v.as_str().into()])),
        );
        frame.render_widget(Paragraph::new(lines).block(self.block(self.title).bold()), facts);

        self.draw_stages(frame, forward, " → w stronę serwera ", &self.forward);
        self.draw_stages(frame, back, " ← w stronę klienta ", &self.back);

        let visible = log.height.saturating_sub(2) as usize;
        let lines: Vec<_> = self
            .log
            .iter()
            .skip(self.log.len().saturating_sub(visible))
            .map(|(time, kind, text)| {
                Line::from(vec![format!("{time} ").dark_gray(), text.as_str().fg(kind.color())])
            })
            .collect();
        frame.render_widget(Paragraph::new(lines).block(self.block(" Dziennik ")), log);

        if let Some(text) = &self.input {
            let room = input.width.saturating_sub(3) as usize;
            let skip = text.chars().count().saturating_sub(room);
            let shown: String = text.chars().skip(skip).collect();
            let cursor = input.x + 1 + shown.chars().count() as u16;
            frame.render_widget(Paragraph::new(shown).block(self.block(" Twoja wiadomość ")), input);
            frame.set_cursor_position((cursor, input.y + 1));
            frame.render_widget(
                "Enter wyślij · Tab automat wł./wył. · F5 nowy obwód · Esc wyjście".dark_gray(),
                help,
            );
        } else {
            frame.render_widget("q lub Esc: wyjście".dark_gray(), help);
        }
    }

    /// Cała trasa z podświetlonym miejscem tego okna.
    fn path(&self) -> Line<'static> {
        let mut spans = vec![];
        for (i, name) in PATH.into_iter().enumerate() {
            if i > 0 {
                spans.push(" ──▶ ".dark_gray());
            }
            spans.push(if i == self.position {
                format!(" {name} ").fg(Color::Black).bg(self.color).bold()
            } else {
                name.dark_gray()
            });
        }
        Line::from(spans)
    }

    fn block(&self, title: &'static str) -> Block<'static> {
        Block::bordered().title(title).border_style(Style::new().fg(self.color))
    }

    fn draw_stages(&self, frame: &mut Frame, area: Rect, title: &'static str, stages: &[Stage]) {
        let lines: Vec<_> = stages
            .iter()
            .map(|s| {
                let text: Span = match s.plain {
                    true => s.text.as_str().green().bold(),
                    false => s.text.as_str().yellow(),
                };
                Line::from(vec![format!("{:<17}", s.label).into(), text])
            })
            .collect();
        frame.render_widget(Paragraph::new(lines).block(self.block(title)), area);
    }
}

/// Minuty, sekundy i milisekundy: wystarcza do porównania pięciu okien.
fn clock() -> String {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    format!("{:02}:{:02}.{:03}", ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

pub fn run(mut view: View, updates: Receiver<Update>, commands: Option<Sender<Command>>) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = (|| {
        loop {
            updates.try_iter().for_each(|u| view.apply(u));
            terminal.draw(|f| view.draw(f))?;
            if !event::poll(Duration::from_millis(50))? {
                continue;
            }
            let Event::Key(key) = event::read()? else { continue };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            let ctrl_c = key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
            if ctrl_c || key.code == KeyCode::Esc {
                return Ok(());
            }
            let (Some(input), Some(commands)) = (&mut view.input, &commands) else {
                if key.code == KeyCode::Char('q') {
                    return Ok(());
                }
                continue;
            };
            let command = match key.code {
                KeyCode::Enter if !input.trim().is_empty() => Command::Send(std::mem::take(input)),
                KeyCode::Tab => Command::ToggleAuto,
                KeyCode::F(5) => Command::Rebuild,
                KeyCode::Backspace => {
                    input.pop();
                    continue;
                }
                KeyCode::Char(c) if input.len() + c.len_utf8() <= MAX_MESSAGE => {
                    input.push(c);
                    continue;
                }
                _ => continue,
            };
            let _ = commands.send(command);
        }
    })();
    ratatui::restore();
    result
}

/// Tryb bez interfejsu: dziennik na standardowe wyjście.
pub fn run_plain(updates: Receiver<Update>) {
    for update in updates {
        match update {
            Update::Log(_, text) => println!("{} {text}", clock()),
            Update::Fact(name, value) => println!("{} {name}: {value}", clock()),
            Update::Cell(_, stages) => {
                for s in stages {
                    println!("      {:<17}{}", s.label, s.text);
                }
            }
        }
    }
}
