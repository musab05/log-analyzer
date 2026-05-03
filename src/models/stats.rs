use std::collections::HashMap;

pub struct LogStats {
    pub total: usize,
    pub level_counts: HashMap<String, usize>,
    pub top_messages: Vec<(String, usize)>,
    pub error_rate: f64,
}
