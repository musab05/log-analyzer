use crate::models::entry::LogEntry;
use crate::models::stats::LogStats;

pub fn compute(logs: &Vec<LogEntry>) -> LogStats {
    use std::collections::HashMap;

    let total = logs.len();

    let mut level_counts = HashMap::new();
    let mut message_counts = HashMap::new();

    for log in logs {
        *level_counts.entry(log.level.clone()).or_insert(0) += 1;
        *message_counts.entry(log.message.clone()).or_insert(0) += 1;
    }
    

    let mut top_messages: Vec<(String, usize)> = message_counts.into_iter().collect();
    top_messages.sort_by(|a, b| b.1.cmp(&a.1));
    top_messages.truncate(3);

    let error_count = *level_counts.get("ERROR").unwrap_or(&0);

    let error_rate = if error_count > 0 {
        (error_count as f64 / total as f64) * 100.0
    } else {
        0.0
    };
    

    LogStats {
        total,
        level_counts,
        top_messages,
        error_rate,
    }
}
