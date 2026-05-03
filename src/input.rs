use crate::app::{App, AppState, FilterState};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

pub fn handle_input(key: KeyEvent, app: &mut App) {
    if key.kind != KeyEventKind::Press {
        return;
    }

    if key.code == KeyCode::Esc {
        app.state = AppState::MainMenue;
        app.log_scroll_offset = 0;
        app.input_buffer.clear();
        return;
    }

    match app.state {
        AppState::MainMenue => handle_main_menue(key, app),
        AppState::FilterLogs => {
            if key.code == KeyCode::Tab {
                app.filter_state = match app.filter_state {
                    FilterState::Level => FilterState::Keyword,
                    FilterState::Keyword => FilterState::Level,
                };
                app.log_scroll_offset = 0;
            } else {
                match app.filter_state {
                    FilterState::Keyword => {
                        if key.code == KeyCode::Up {
                            app.log_scroll_offset = app.log_scroll_offset.saturating_sub(1);
                        } else if key.code == KeyCode::Down {
                            app.log_scroll_offset = app.log_scroll_offset.saturating_add(1);
                        } else if key.code == KeyCode::PageUp {
                            app.log_scroll_offset = app.log_scroll_offset.saturating_sub(10);
                        } else if key.code == KeyCode::PageDown {
                            app.log_scroll_offset = app.log_scroll_offset.saturating_add(10);
                        } else {
                            handle_text_input(key, app);
                        }
                    }
                    FilterState::Level => handle_level_menu(key, app),
                }
            }
        }
        AppState::SearchLogs => {
            if key.code == KeyCode::Up {
                app.log_scroll_offset = app.log_scroll_offset.saturating_sub(1);
            } else if key.code == KeyCode::Down {
                app.log_scroll_offset = app.log_scroll_offset.saturating_add(1);
            } else if key.code == KeyCode::PageUp {
                app.log_scroll_offset = app.log_scroll_offset.saturating_sub(10);
            } else if key.code == KeyCode::PageDown {
                app.log_scroll_offset = app.log_scroll_offset.saturating_add(10);
            } else {
                handle_text_input(key, app);
            }
        }
        _ => {}
    }
}

fn handle_level_menu(key: KeyEvent, app: &mut App) {
    match key.code {
        KeyCode::Up => {
            if app.filter_level_selected > 0 {
                app.filter_level_selected -= 1;
                app.log_scroll_offset = 0;
            }
        }
        KeyCode::Down => {
            if app.filter_level_selected < 3 {
                app.filter_level_selected += 1;
                app.log_scroll_offset = 0;
            }
        }
        KeyCode::PageUp => {
            app.log_scroll_offset = app.log_scroll_offset.saturating_sub(10);
        }
        KeyCode::PageDown => {
            app.log_scroll_offset = app.log_scroll_offset.saturating_add(10);
        }
        _ => {}
    }
}

fn handle_text_input(key: KeyEvent, app: &mut App) {
    if let KeyCode::Char(c) = key.code {
        app.input_buffer.push(c);
        app.log_scroll_offset = 0;
    } else if let KeyCode::Backspace = key.code {
        app.input_buffer.pop();
        app.log_scroll_offset = 0;
    }
}

fn handle_main_menue(key: KeyEvent, app: &mut App) {
    match key.code {
        KeyCode::Up => {
            if app.selected > 0 {
                app.selected -= 1;
            }
        }
        KeyCode::Down => {
            if app.selected < 6 {
                app.selected += 1;
            }
        }
        KeyCode::Enter => match app.selected {
            0 => app.state = AppState::CountLogs,
            1 => app.state = AppState::SearchLogs,
            2 => app.state = AppState::FilterLogs,
            3 => app.state = AppState::StatsView,
            4 => app.state = AppState::TopErrors,
            5 => app.state = AppState::LiveMonitor,
            6 => app.state = AppState::Exit,
            _ => {}
        },
        _ => {}
    }
}
