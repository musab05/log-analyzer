use crate::models::entry::LogEntry;

pub fn by_term(logs: &Vec<LogEntry>, search_term: String) -> Vec<&LogEntry> {
    let lower_term = search_term.to_lowercase();
    logs.iter()
        .filter(|log| log.message.to_lowercase().contains(&lower_term))
        .collect()
}
