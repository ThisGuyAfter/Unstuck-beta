//! Room Reset without a vision model: the person says what they see.
//! Actions come only from those observations, never from guesses.

use crate::model::SupportLevel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    Rubbish,
    Dishes,
    Clothes,
    Papers,
    OutOfPlace,
    Bedding,
    Surface,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomAction {
    pub group: &'static str,
    pub text: &'static str,
    pub minutes: u32,
}

const ALL: &[(Seen, &str, &str, u32)] = &[
    (
        Seen::Rubbish,
        "Clear",
        "Put the rubbish you can see into a bag.",
        4,
    ),
    (
        Seen::Dishes,
        "Clear",
        "Take cups and dishes to the kitchen.",
        4,
    ),
    (
        Seen::Clothes,
        "Gather",
        "Put loose clothes in one spot: hamper or chair.",
        5,
    ),
    (
        Seen::Papers,
        "Gather",
        "Stack loose papers in one pile. No reading yet.",
        4,
    ),
    (
        Seen::OutOfPlace,
        "Gather",
        "Put things that live elsewhere into one basket.",
        6,
    ),
    (
        Seen::Bedding,
        "Reset",
        "Straighten the bedding or blankets.",
        4,
    ),
    (Seen::Surface, "Reset", "Clear and wipe one surface.", 6),
];

/// The order of a reset. Photo findings only add detail to these.
pub const PASSES: [(Seen, &str, &str); 6] = [
    (
        Seen::Rubbish,
        "Rubbish",
        "Grab a bag. Bin anything that is obviously rubbish.",
    ),
    (
        Seen::Dishes,
        "Dishes",
        "Carry cups and dishes to the kitchen. No washing yet.",
    ),
    (
        Seen::Clothes,
        "Clothes and shoes",
        "Clothes to the hamper or one chair. Shoes by the door.",
    ),
    (
        Seen::OutOfPlace,
        "Strays",
        "Put things that live somewhere else into one basket or pile.",
    ),
    (
        Seen::Bedding,
        "Soft things",
        "Fold the blankets and straighten the cushions.",
    ),
    (
        Seen::Surface,
        "One surface",
        "Clear just one table or counter.",
    ),
];

/// With lots of help only the first action is offered at a time.
pub fn plan(observed: &[Seen], support: SupportLevel) -> (Vec<RoomAction>, usize) {
    let actions: Vec<RoomAction> = ALL
        .iter()
        .filter(|(s, ..)| observed.contains(s))
        .map(|&(_, group, text, minutes)| RoomAction {
            group,
            text,
            minutes,
        })
        .collect();
    let visible = if support == SupportLevel::Lots {
        actions.len().min(1)
    } else {
        actions.len()
    };
    (actions, visible)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub title: String,
    pub text: String,
    /// What the photo suggested, empty if nothing.
    pub hint: String,
}

/// The whole plan. Jobs the photo has something to say about come first; the
/// rest stay, because a model missing a thing does not mean it is not there.
pub fn jobs(hints: &[(Seen, String)]) -> Vec<Job> {
    let mut out: Vec<Job> = PASSES
        .iter()
        .map(|&(kind, title, text)| {
            let hint: Vec<&str> = hints
                .iter()
                .filter(|h| h.0 == kind)
                .map(|h| h.1.as_str())
                .collect();
            Job {
                title: title.to_string(),
                text: text.to_string(),
                hint: hint.join("; "),
            }
        })
        .collect();
    out.sort_by_key(|j| j.hint.is_empty());
    out
}
