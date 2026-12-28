//! Turns a task sentence and a support level into steps.

use crate::intent::Intent;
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
    /// No bundled knowledge fits. We ask instead of inventing filler.
    NeedsDetail {
        original: String,
        question: String,
    },
}

fn find(intent: &Intent) -> Option<&'static Playbook> {
    PLAYBOOKS
        .iter()
        .find(|b| intent.has_any(b.verbs) && (b.objects.is_empty() || intent.has_any(b.objects)))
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
    let Some(book) = find(&intent) else {
        let question = if intent.words.len() < 2 {
            "What would you like to do with it?".to_string()
        } else {
            format!(
                "What are the parts of \u{201c}{}\u{201d}? A few words for each is enough.",
                intent.task
            )
        };
        return Outcome::NeedsDetail {
            original: intent.original,
            question,
        };
    };
    let mut steps = render(book.phases, support);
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
