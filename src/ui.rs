use ratatui::{
    Frame,
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

use crate::app::{App, AppState, FilterState};
use crate::commands;
use crate::parser;

pub fn draw(f: &mut Frame, app: &App) {
    match app.state {
        AppState::MainMenue => draw_main_menue(f, app),
        AppState::StatsView => draw_stats(f, app),
        AppState::CountLogs => draw_count(f, app),
        AppState::TopErrors => draw_top_errors(f, app),
        AppState::SearchLogs => draw_search(f, app),
        AppState::FilterLogs => draw_filter_placeholder(f, app),
        _ => draw_placeholder(f, app),
    }
}

fn draw_count(f: &mut Frame, app: &App) {
    let (info, error, warning) = commands::count::levels(&app.logs);
    let text = format!(
        "Total Logs: {}\n\nINFO: {}\nWARN: {}\nERROR: {}",
        app.logs.len(),
        info,
        warning,
        error
    );

    let paragraph =
        Paragraph::new(text).block(Block::default().title("Count Logs").borders(Borders::ALL));
    f.render_widget(paragraph, f.area());
}

fn draw_top_errors(f: &mut Frame, app: &App) {
    let errors = commands::top_errors::find(&app.logs);

    let mut items = vec![ListItem::new("Top Error Messages:")];
    items.push(ListItem::new("-------------------"));

    for (msg, count) in errors.iter().take(10) {
        items.push(ListItem::new(format!("{}: {}", count, msg)));
    }

    let list = List::new(items).block(Block::default().title("Top Errors").borders(Borders::ALL));
    f.render_widget(list, f.area());
}

fn draw_search(f: &mut Frame, app: &App) {
    let mut display_text = format!(
        "Type to search: {}_\nUse Up/Down or PgUp/PgDn arrows to scroll results.\n\n",
        app.input_buffer
    );

    if !app.input_buffer.is_empty() {
        let results = commands::search::by_term(&app.logs, app.input_buffer.clone());
        display_text.push_str(&format!(
            "Found {} results (showing offset {}):\n",
            results.len(),
            app.log_scroll_offset
        ));
        for log in results.iter().skip(app.log_scroll_offset).take(15) {
            display_text.push_str(&format!(
                "{} [{}] {}\n",
                log.timestamp, log.level, log.message
            ));
        }
    }

    let paragraph = Paragraph::new(display_text)
        .block(Block::default().title("Search Logs").borders(Borders::ALL));
    f.render_widget(paragraph, f.area());
}

fn draw_filter_placeholder(f: &mut Frame, app: &App) {
    let mode = match app.filter_state {
        FilterState::Level => "Level",
        FilterState::Keyword => "Keyword",
    };

    let mut display_text = format!(
        "Filter Mode: {} (Press TAB to toggle)\nUse Up/Down or PgUp/PgDn to scroll logs.\n\n",
        mode
    );

    let levels = ["ERROR", "WARN", "INFO", "DEBUG"];
    let (results, filter_term) = match app.filter_state {
        FilterState::Level => {
            for (i, lvl) in levels.iter().enumerate() {
                if i == app.filter_level_selected {
                    display_text.push_str(&format!("  > [{}]\n", lvl));
                } else {
                    display_text.push_str(&format!("    {}\n", lvl));
                }
            }
            display_text.push_str("\n");

            let term = levels[app.filter_level_selected].to_string();
            (commands::filter::by_level(&app.logs, term.clone()), term)
        }
        FilterState::Keyword => {
            display_text.push_str(&format!("Type to filter: {}_\n\n", app.input_buffer));
            (
                commands::filter::by_keyword(&app.logs, app.input_buffer.clone()),
                app.input_buffer.clone(),
            )
        }
    };

    if !filter_term.is_empty() {
        display_text.push_str(&format!(
            "Found {} results (showing offset {}):\n",
            results.len(),
            app.log_scroll_offset
        ));
        for log in results.iter().skip(app.log_scroll_offset).take(13) {
            display_text.push_str(&format!(
                "{} [{}] {}\n",
                log.timestamp, log.level, log.message
            ));
        }
    }

    let paragraph = Paragraph::new(display_text)
        .block(Block::default().title("Filter Logs").borders(Borders::ALL));
    f.render_widget(paragraph, f.area());
}

fn draw_placeholder(f: &mut Frame, app: &App) {
    let state_name = match app.state {
        AppState::CountLogs => "Count Logs View",
        AppState::SearchLogs => "Search Logs View",
        AppState::FilterLogs => "Filter Logs View",
        AppState::TopErrors => "Top Errors View",
        AppState::LiveMonitor => "Live Monitor View",
        _ => "Unknown View",
    };

    let text = format!(
        "{} is under construction...\nPress ESC to go back.",
        state_name
    );
    let paragraph =
        Paragraph::new(text).block(Block::default().title("Coming Soon").borders(Borders::ALL));

    f.render_widget(paragraph, f.area());
}

fn draw_main_menue(f: &mut Frame, app: &App) {
    let items = [
        "Count Logs",
        "Search Logs",
        "Filter Logs",
        "Log Statistics",
        "Top Errors",
        "LiveMonitor",
        "Exit",
    ];

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            if i == app.selected {
                ListItem::new(*item).style(Style::default().fg(Color::Yellow))
            } else {
                ListItem::new(*item)
            }
        })
        .collect();

    let list =
        List::new(list_items).block(Block::default().title("Log Analyzer").borders(Borders::ALL));

    f.render_widget(list, f.area());
}

fn draw_stats(f: &mut Frame, app: &App) {
    let stats = parser::statistics::compute(&app.logs);

    let mut text = format!(
        "Overall Statistics:\n\nTotal logs processed: {}\nError rate: {:.2}%\n\nLevel Breakdown:\n",
        stats.total, stats.error_rate
    );

    for (level, count) in &stats.level_counts {
        text.push_str(&format!("{}: {}\n", level, count));
    }

    text.push_str("\nTop 3 Messages:\n");
    for (msg, count) in &stats.top_messages {
        text.push_str(&format!("  {}: {} occurrences\n", msg, count));
    }

    let paragraph = Paragraph::new(text).block(
        Block::default()
            .title("Log Statistics")
            .borders(Borders::ALL),
    );

    f.render_widget(paragraph, f.area());
}
