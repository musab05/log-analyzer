use crate::models::entry::LogEntry;

pub fn levels(logs: &Vec<LogEntry>) -> (i32, i32, i32) {
    let mut info_count = 0;
    let mut error_count = 0;
    let mut warning_count = 0;

    for log in logs {
        if log.level.contains("INFO") {
            info_count += 1;
        } else if log.level.contains("ERROR") {
            error_count += 1;
        } else if log.level.contains("WARN") {
            warning_count += 1;
        }
    }

    (info_count, error_count, warning_count)
}
