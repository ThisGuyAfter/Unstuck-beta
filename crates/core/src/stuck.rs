//! Small tools for common executive-function sticking points.

/// Why something is being avoided, and one thing to try.
pub const AVOIDING: [(&str, &str); 5] = [
    (
        "It's boring",
        "Add something you like: music, a podcast, or company. Then do 5 minutes.",
    ),
    (
        "It feels too big",
        "Ignore the whole thing. Do only the first tiny step.",
    ),
    (
        "I don't know how",
        "Your only job is to find out: search it or ask one person.",
    ),
    (
        "I'm dreading it",
        "Open it and just look for 2 minutes. You are allowed to stop there.",
    ),
    (
        "It has to be perfect",
        "Make a deliberately rough version first. Fixing is easier than starting.",
    ),
];

/// Times are minutes after midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaveBy {
    pub get_ready: u32,
    pub leave: u32,
}

const DAY: u32 = 24 * 60;
/// Added because getting out of the door takes longer than expected.
pub const BUFFER: u32 = 10;

pub fn leave_by(arrive: u32, travel: u32, ready: u32) -> LeaveBy {
    let back = |from: u32, by: u32| (from % DAY + DAY - by % DAY) % DAY;
    let leave = back(arrive, travel.saturating_add(BUFFER));
    LeaveBy {
        get_ready: back(leave, ready),
        leave,
    }
}

pub fn parse_clock(text: &str) -> Option<u32> {
    let (h, m) = text.split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.get(..2)?.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn clock(minutes: u32) -> String {
    let (h, m) = (minutes / 60 % 24, minutes % 60);
    let half = if h < 12 { "am" } else { "pm" };
    format!("{}:{m:02} {half}", (h + 11) % 12 + 1)
}

/// A calendar file with an alert at each time, so the phone does the reminding.
/// `date` is YYYY-MM-DD in local time.
pub fn calendar(date: &str, plan: LeaveBy) -> String {
    let day = date.replace('-', "");
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Unstuck//EN\r\n");
    for (name, at) in [
        ("Start getting ready", plan.get_ready),
        ("Leave now", plan.leave),
    ] {
        let time = format!("{day}T{:02}{:02}00", at / 60, at % 60);
        out += &format!(
            "BEGIN:VEVENT\r\nUID:unstuck-{time}-{at}\r\nDTSTAMP:{time}\r\nDTSTART:{time}\r\nDURATION:PT5M\r\nSUMMARY:{name}\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:{name}\r\nTRIGGER:PT0M\r\nEND:VALARM\r\nEND:VEVENT\r\n"
        );
    }
    out + "END:VCALENDAR\r\n"
}
