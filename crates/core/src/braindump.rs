//! Splits an unsorted dump into separate thoughts. Nothing is categorised.

pub fn split(text: &str) -> Vec<String> {
    text.lines()
        .flat_map(|l| l.split(';'))
        .map(|l| {
            let l = l.trim();
            let l = l.trim_start_matches(['-', '*', '•']).trim_start();
            l.strip_prefix("[ ]").unwrap_or(l).trim().to_string()
        })
        .filter(|l| !l.is_empty())
        .collect()
}
