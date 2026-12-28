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
