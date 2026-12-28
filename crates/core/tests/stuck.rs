use unstuck_core::stuck::{calendar, clock, leave_by, parse_clock};

#[test]
fn leave_by_counts_backwards_and_wraps_midnight() {
    let plan = leave_by(parse_clock("09:00").unwrap(), 20, 30);
    assert_eq!(
        (clock(plan.get_ready), clock(plan.leave)),
        ("8:00 am".into(), "8:30 am".into())
    );
    assert_eq!(clock(leave_by(10, 20, 0).leave), "11:40 pm");
    assert_eq!(clock(parse_clock("12:05").unwrap()), "12:05 pm");
    assert!(parse_clock("25:00").is_none() && parse_clock("").is_none());
    let file = calendar("2026-12-28", plan);
    assert!(file.contains("DTSTART:20261228T080000") && file.matches("BEGIN:VALARM").count() == 2);
}
