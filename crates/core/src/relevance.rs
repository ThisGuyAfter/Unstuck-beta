//! Rejects plans that drift from the task. Meant for any model-generated plan
//! before it is shown; also run over the bundled playbooks in tests.

use crate::intent::{tokenize, Intent};

const FILLER: &[&str] = &[
    "decide what",
    "do the first small action",
    "gather supplies",
    "gather your supplies",
    "make a plan",
    "stay motivated",
    "check what remains",
];

const STOP: &[&str] = &[
    "the", "and", "for", "with", "from", "this", "that", "your", "into", "some", "please",
    "organize", "organise", "clean", "tidy", "make", "finish", "start", "complete", "do",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    TooFewSteps,
    Filler(String),
    Duplicate(String),
    OffTopic,
}

fn stem(word: &str) -> &str {
    word.strip_suffix('s')
        .filter(|w| w.len() > 2)
        .unwrap_or(word)
}

pub fn check(task: &str, steps: &[&str]) -> Result<(), Problem> {
    if steps.len() < 2 {
        return Err(Problem::TooFewSteps);
    }
    let mut seen: Vec<String> = Vec::new();
    for s in steps {
        let lower = s.to_lowercase();
        if FILLER.iter().any(|f| lower.contains(f)) {
            return Err(Problem::Filler(s.to_string()));
        }
        let key = tokenize(s).join(" ");
        if key.is_empty() || seen.contains(&key) {
            return Err(Problem::Duplicate(s.to_string()));
        }
        seen.push(key);
    }
    let anchors: Vec<String> = Intent::parse(task)
        .words
        .into_iter()
        .filter(|w| w.len() > 2 && !STOP.contains(&w.as_str()))
        .collect();
    let mentioned = steps
        .iter()
        .flat_map(|s| tokenize(s))
        .any(|w| anchors.iter().any(|a| stem(a) == stem(&w)));
    if anchors.is_empty() || mentioned {
        Ok(())
    } else {
        Err(Problem::OffTopic)
    }
}
