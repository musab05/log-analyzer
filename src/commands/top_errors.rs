use crate::models::entry::LogEntry;

pub fn find(logs: &Vec<LogEntry>) -> Vec<(String, usize)> {
    use std::collections::HashMap;

    let mut error_map = HashMap::new();

    for log in logs {
        if log.level == "ERROR" {
            *error_map.entry(log.message.clone()).or_insert(0) += 1;
        }
    }

    let mut vec: Vec<(String, usize)> = error_map.into_iter().collect();

    vec.sort_by(|a, b| b.1.cmp(&a.1));
    vec
}
