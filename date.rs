//! Calendar dates without a clock, and repeat rules.

/// Days since 1970-01-01.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date(pub i64);

fn month_len(y: i64, m: u32) -> u32 {
    match m {
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

impl Date {
    pub fn from_ymd(y: i64, m: u32, d: u32) -> Option<Date> {
        if !(1..=9999).contains(&y) || !(1..=12).contains(&m) || d == 0 || d > month_len(y, m) {
            return None;
        }
        let y2 = if m <= 2 { y - 1 } else { y };
        let era = y2.div_euclid(400);
        let yoe = y2 - era * 400;
        let mp = i64::from((m + 9) % 12);
        let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Some(Date(era * 146_097 + doe - 719_468))
    }

    pub fn ymd(self) -> (i64, u32, u32) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        (yoe + era * 400 + i64::from(m <= 2), m, d)
    }

    pub fn parse(s: &str) -> Option<Date> {
        let mut it = s.split('-');
        let y = it.next()?.parse().ok()?;
        let m = it.next()?.parse().ok()?;
        let d = it.next()?.parse().ok()?;
        it.next().is_none().then(|| Date::from_ymd(y, m, d))?
    }

    pub fn iso(self) -> String {
        let (y, m, d) = self.ymd();
        format!("{y:04}-{m:02}-{d:02}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    EveryDays(u32),
    /// Keeps the intended day so 31 Jan -> 28 Feb -> 31 Mar.
    Monthly {
        day: u32,
    },
}

impl Repeat {
    /// The first occurrence after `today`, skipping missed ones so that a
    /// break never creates a backlog.
    pub fn next(self, due: Date, today: Date) -> Date {
        match self {
            Repeat::EveryDays(n) => {
                let n = i64::from(n.max(1));
                let missed = (today.0 - due.0).max(0) / n;
                Date(due.0 + (missed + 1) * n)
            }
            Repeat::Monthly { day } => {
                let (mut y, mut m, _) = due.max(today).ymd();
                loop {
                    let d = day.clamp(1, month_len(y, m));
                    if let Some(c) = Date::from_ymd(y, m, d) {
                        if c > due && c > today {
                            return c;
                        }
                    }
                    if m == 12 {
                        y += 1;
                        m = 1;
                    } else {
                        m += 1;
                    }
                    if y > 9999 {
                        return due;
                    }
                }
            }
        }
    }
}
