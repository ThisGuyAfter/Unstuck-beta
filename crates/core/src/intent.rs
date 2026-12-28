//! Reads a task sentence into words the planner can match on.
//! Matching is on whole words, so "unpack" never matches "pack" and
//! "email" never matches "mail".

const LEAD_INS: &[&str] = &[
    "please ",
    "i need to ",
    "i have to ",
    "i want to ",
    "i should ",
    "i've got to ",
    "i gotta ",
    "need to ",
    "have to ",
    "want to ",
    "remember to ",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent {
    /// The task exactly as typed, trimmed.
    pub original: String,
    /// Without "I need to" style lead-ins.
    pub task: String,
    /// Lower-case words of `task`.
    pub words: Vec<String>,
    /// Items named after "including" / "especially".
    pub extras: Vec<String>,
}

impl Intent {
    pub fn parse(input: &str) -> Self {
        let original = input.trim().trim_end_matches(['.', '!']).to_string();
        let mut task = original.clone();
        loop {
            let lower = task.to_ascii_lowercase();
            match LEAD_INS.iter().find(|p| lower.starts_with(**p)) {
                Some(p) => task = task[p.len()..].to_string(),
                None => break,
            }
        }
        let lower = task.to_ascii_lowercase();
        let mut extras = Vec::new();
        let mut head_end = lower.len();
        for marker in ["including ", "especially "] {
            if let Some(i) = lower.find(marker) {
                head_end = i;
                extras = task[i + marker.len()..]
                    .split(',')
                    .flat_map(|p| p.split(" and "))
                    .map(|p| p.trim().trim_start_matches("and ").to_string())
                    .filter(|p| !p.is_empty())
                    .collect();
                break;
            }
        }
        let words = tokenize(&lower[..head_end]);
        Intent {
            original,
            task,
            words,
            extras,
        }
    }

    pub fn has(&self, word: &str) -> bool {
        self.words.iter().any(|w| w == word)
    }

    pub fn has_any(&self, words: &[&str]) -> bool {
        words.iter().any(|w| self.has(w))
    }
}

pub fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}
