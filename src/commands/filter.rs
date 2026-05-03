use crate::models::entry::LogEntry;

pub fn by_level(logs: &Vec<LogEntry>, filter_term: String) -> Vec<&LogEntry> {
    let lower_term = filter_term.to_lowercase();
    logs.iter()
        .filter(|log| log.level.to_lowercase().contains(&lower_term))
        .collect()
}

pub fn by_keyword(logs: &Vec<LogEntry>, filter_term: String) -> Vec<&LogEntry> {
    let lower_term = filter_term.to_lowercase();
    logs.iter()
        .filter(|log| log.message.to_lowercase().contains(&lower_term))
        .collect()
}
