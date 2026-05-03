use std::fs::File;
use std::io::Read;

use crate::models::entry::LogEntry;

pub fn parser() -> Vec<LogEntry> {
    let mut file = File::open("Zookeeper_2k.log").expect("Failed to open file");

    let mut contents = String::new();

    file.read_to_string(&mut contents)
        .expect("Failed to read file");

    let mut logs: Vec<LogEntry> = Vec::new();

    for line in contents.lines() {
        let parts: Vec<&str> = line.split(" - ").collect();

        if parts.len() >= 3 {
            let level_and_context: Vec<&str> = parts[1].split_whitespace().collect();

            let level = level_and_context.get(0).unwrap_or(&"UNKNOWN").to_string();

            let context = level_and_context[1..].join(" ");

            let log = LogEntry {
                timestamp: parts[0].to_string(),
                level,
                context,
                message: parts[2..].join(" - "),
            };
            logs.push(log);
        }
    }
    logs
}
