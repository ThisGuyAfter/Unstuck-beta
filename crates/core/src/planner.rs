//! Turns a task sentence and a support level into steps.

use crate::everyday::{EVERYDAY, GENERAL};
use crate::intent::{tokenize, Intent};
use crate::model::SupportLevel;
use crate::playbooks::{Phase, Playbook, PLAYBOOKS};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    pub text: String,
    pub minutes: u32,
    /// Extra lines shown under a grouped step.
    pub details: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub original: String,
    pub kind: String,
    pub support: SupportLevel,
    pub steps: Vec<PlanStep>,
}

impl Plan {
    pub fn total_minutes(&self) -> u32 {
        self.steps.iter().map(|s| s.minutes).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Planned(Plan),
    /// There is nothing to plan (empty input).
    NeedsDetail {
        original: String,
        question: String,
    },
}

const DETERMINERS: &[&str] = &["the", "a", "an", "my", "our", "some", "up", "out"];

/// The person's sentence without its leading verb: "Fix the sink" -> "the sink".
fn object(task: &str, verb_words: usize) -> String {
    let words: Vec<&str> = task.split_whitespace().collect();
    let mut rest = words.get(verb_words..).unwrap_or(&[]);
    while rest
        .first()
        .is_some_and(|w| ["up", "out", "for", "to"].contains(w))
    {
        rest = &rest[1..];
    }
    if rest.is_empty() || rest.iter().all(|w| DETERMINERS.contains(w)) {
        task.to_string()
    } else {
        rest.join(" ")
    }
}

/// A specific playbook, else the kind of action, else the general one.
fn find(intent: &Intent) -> (&'static Playbook, String) {
    let task = intent.task.as_str();
    if let Some(book) = PLAYBOOKS
        .iter()
        .find(|b| intent.has_any(b.verbs) && (b.objects.is_empty() || intent.has_any(b.objects)))
    {
        return (book, task.to_string());
    }
    let starts = |verb: &str| {
        let v = tokenize(verb);
        intent.words.starts_with(&v).then_some(v.len())
    };
    for book in EVERYDAY {
        if let Some(n) = book.verbs.iter().find_map(|v| starts(v)) {
            return (book, object(task, n));
        }
    }
    // A bare noun such as "taxes" or "dentist".
    match EVERYDAY.iter().find(|b| intent.has_any(b.objects)) {
        Some(book) => (book, task.to_string()),
        None => (&GENERAL, task.to_string()),
    }
}

fn step(text: &str, minutes: u32) -> PlanStep {
    PlanStep {
        text: text.to_string(),
        minutes: minutes.max(1),
        details: Vec::new(),
    }
}

/// Splits `total` minutes over `n` steps, at least one each.
fn split_minutes(total: u32, n: usize) -> Vec<u32> {
    let n = n.max(1) as u32;
    (0..n)
        .map(|i| (total / n + u32::from(i < total % n)).max(1))
        .collect()
}

fn render(phases: &[Phase], support: SupportLevel) -> Vec<PlanStep> {
    match support {
        SupportLevel::Some => phases.iter().map(|p| step(p.some, p.minutes)).collect(),
        SupportLevel::Lots => phases
            .iter()
            .flat_map(|p| {
                p.lots
                    .iter()
                    .zip(split_minutes(p.minutes, p.lots.len()))
                    .map(|(t, m)| step(t, m))
            })
            .collect(),
        SupportLevel::Little => {
            let mut out: Vec<PlanStep> = Vec::new();
            for p in phases {
                match out.last_mut() {
                    Some(last) if last.text == p.group => {
                        last.minutes += p.minutes;
                        last.details.push(p.some.to_string());
                    }
                    _ => out.push(PlanStep {
                        text: p.group.to_string(),
                        minutes: p.minutes,
                        details: vec![p.some.to_string()],
                    }),
                }
            }
            out
        }
    }
}

pub fn plan(input: &str, support: SupportLevel) -> Outcome {
    let intent = Intent::parse(input);
    if intent.words.is_empty() {
        return Outcome::NeedsDetail {
            original: intent.original,
            question: "What is the task?".to_string(),
        };
    }
    let (book, x) = find(&intent);
    let mut steps = render(book.phases, support);
    let fill = |text: &mut String| *text = text.replace("{x}", &x).replace("{t}", &intent.task);
    for s in &mut steps {
        fill(&mut s.text);
        s.details.iter_mut().for_each(fill);
    }
    for extra in &intent.extras {
        steps.push(step(
            &format!("Also handle {extra}, which you mentioned."),
            5,
        ));
    }
    Outcome::Planned(Plan {
        original: intent.original,
        kind: book.name.to_string(),
        support,
        steps,
    })
}

/// Builds a plan from parts the person listed, for tasks with no playbook.
pub fn plan_from_parts(original: &str, parts: &[&str], support: SupportLevel) -> Option<Plan> {
    let parts: Vec<&str> = parts
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    let steps = match support {
        SupportLevel::Lots => parts
            .iter()
            .flat_map(|p| {
                [
                    step(&format!("Get what you need in front of you for: {p}"), 2),
                    step(p, 8),
                ]
            })
            .collect(),
        SupportLevel::Some => parts.iter().map(|p| step(p, 10)).collect(),
        SupportLevel::Little => vec![PlanStep {
            text: original.trim().to_string(),
            minutes: 10 * parts.len() as u32,
            details: parts.iter().map(|p| p.to_string()).collect(),
        }],
    };
    Some(Plan {
        original: original.trim().to_string(),
        kind: "your-parts".into(),
        support,
        steps,
    })
}
