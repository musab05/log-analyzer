mod app;
mod commands;
mod input;
mod models;
mod parser;
mod ui;

use app::App;
use clap::{Parser, Subcommand};
use parser::log_parser::parser;

#[derive(Parser)]
#[command(name = "log-analyzer")]
#[command(about = "A CLI and TUI log analyzer tool")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Count the logs by info, error, warning
    Count,
    /// Search the logs for a specific term
    Search { term: String },
    /// Filter the logs by level or keyword
    Filter {
        #[arg(short, long)]
        level: Option<String>,
        #[arg(short, long)]
        keyword: Option<String>,
    },
    /// Log statistics
    Stats,
    /// Top errors
    TopErrors,
    /// Live monitor
    Monitor,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    if let Some(cmd) = cli.command {
        // We are in CLI mode
        let logs = parser();

        match cmd {
            Commands::Count => {
                let (info, error, warning) = commands::count::levels(&logs);
                println!(
                    "Count - Info: {}, Error: {}, Warning: {}",
                    info, error, warning
                );
            }
            Commands::Search { term } => {
                let found = commands::search::by_term(&logs, term);
                for log in found {
                    println!("{} - {} - {:?}", log.timestamp, log.level, log.message);
                }
            }
            Commands::Filter { level, keyword } => {
                if let Some(lvl) = level {
                    let filtered = commands::filter::by_level(&logs, lvl);
                    for log in filtered {
                        println!("{} - {} - {:?}", log.timestamp, log.level, log.message);
                    }
                } else if let Some(kw) = keyword {
                    let filtered = commands::filter::by_keyword(&logs, kw);
                    for log in filtered {
                        println!("{} - {} - {:?}", log.timestamp, log.level, log.message);
                    }
                } else {
                    println!("Please provide a --level or --keyword to filter by.");
                }
            }
            Commands::Stats => {
                let stats = parser::statistics::compute(&logs);
                println!("Total logs: {}", stats.total);
                println!("Error rate: {:.2}%", stats.error_rate);
                println!("Top Messages:");
                for (msg, count) in stats.top_messages {
                    println!("  {}: {}", msg, count);
                }
            }
            Commands::TopErrors => {
                let errs = commands::top_errors::find(&logs);
                println!("Top Errors:");
                for (msg, count) in errs {
                    println!("  {}: {}", msg, count);
                }
            }
            Commands::Monitor => {
                commands::monitor::run();
            }
        }
        return Ok(());
    }

    // We are in TUI mode
    let mut app = App::new();

    app.run()?;

    Ok(())
}
