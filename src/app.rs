use crate::input;
use crate::models::entry::LogEntry;
use crate::parser::log_parser::parser;
use crate::ui;

pub enum AppState {
    MainMenue,
    StatsView,
    CountLogs,
    SearchLogs,
    FilterLogs,
    TopErrors,
    LiveMonitor,
    Exit,
}

pub enum FilterState {
    Level,
    Keyword,
}

pub struct App {
    pub state: AppState,
    pub filter_state: FilterState,
    pub filter_level_selected: usize,
    pub selected: usize,
    pub logs: Vec<LogEntry>,
    pub input_buffer: String,
    pub log_scroll_offset: usize,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: AppState::MainMenue,
            filter_state: FilterState::Level,
            filter_level_selected: 0,
            selected: 0,
            logs: parser(),
            input_buffer: String::new(),
            log_scroll_offset: 0,
        }
    }

    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        use crossterm::{
            event::{self, Event},
            execute,
            terminal::{
                EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
            },
        };
        use ratatui::{Terminal, backend::CrosstermBackend};
        use std::io;

        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;

        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        loop {
            terminal.draw(|f| ui::draw(f, self))?;

            if let Event::Key(key) = event::read()? {
                input::handle_input(key, self);
            }

            if matches!(self.state, AppState::Exit) {
                break;
            }
        }

        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

        Ok(())
    }
}
