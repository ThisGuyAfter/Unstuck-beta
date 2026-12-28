use unstuck_core::ai::{self, InferenceBackend, ModelError, NoModel};
use unstuck_core::date::{Date, Repeat};
use unstuck_core::focus::{Focus, StepState};
use unstuck_core::model::{AppData, Routine, SupportLevel, TaskError};
use unstuck_core::planner::{self, Outcome, Plan};
use unstuck_core::relevance::{self, Problem};
use unstuck_core::room::{self, Seen};
use unstuck_core::{braindump, json, store};

const LEVELS: [SupportLevel; 3] = [SupportLevel::Lots, SupportLevel::Some, SupportLevel::Little];

fn planned(task: &str, level: SupportLevel) -> Plan {
    match planner::plan(task, level) {
        Outcome::Planned(p) => p,
        other => panic!("{task}: {other:?}"),
    }
}

const TASKS: &[(&str, &str)] = &[
    ("Organize my closet", "closet"),
    ("I need to delete photos", "photos"),
    ("Fold the laundry", "laundry-fold"),
    ("Do the laundry", "laundry"),
    ("Clean the kitchen", "kitchen"),
    ("Tidy the living room", "living-room"),
    ("Clean my bedroom", "bedroom"),
    ("Clean the bathroom", "bathroom"),
    ("Clear my desk", "desk"),
    ("Reply to the email from Sam", "email-reply"),
    ("Clear my email inbox", "email-inbox"),
    ("Call the dentist", "phone-call"),
    ("Sort the pile of mail", "paperwork"),
    ("Unpack my backpack", "unpacking"),
    ("Pack for the trip", "packing"),
];

#[test]
fn every_playbook_matches_and_stays_relevant_at_each_level() {
    for (task, kind) in TASKS {
        for level in LEVELS {
            let p = planned(task, level);
            assert_eq!(&p.kind, kind, "{task}");
            let lines: Vec<&str> = p
                .steps
                .iter()
                .flat_map(|s| {
                    if s.details.is_empty() {
                        vec![s.text.as_str()]
                    } else {
                        s.details.iter().map(String::as_str).collect()
                    }
                })
                .collect();
            for line in &lines {
                assert!(
                    !line.to_lowercase().contains("decide what"),
                    "{task}: {line}"
                );
            }
        }
    }
}

#[test]
fn support_changes_granularity_without_dropping_work() {
    for (task, _) in TASKS {
        let [lots, some, little] = LEVELS.map(|l| planned(task, l));
        assert!(lots.steps.len() > some.steps.len(), "{task}");
        assert!(
            little.steps.len() < some.steps.len() || some.steps.len() <= 3,
            "{task}"
        );
        let kept: Vec<&String> = little.steps.iter().flat_map(|s| &s.details).collect();
        let full: Vec<&String> = some.steps.iter().map(|s| &s.text).collect();
        assert_eq!(kept, full, "{task}");
        assert_eq!(little.total_minutes(), some.total_minutes(), "{task}");
        assert!(lots.total_minutes() >= some.total_minutes(), "{task}");
        assert!(lots.total_minutes() <= some.total_minutes() + 5, "{task}");
    }
}

#[test]
fn every_task_gets_a_plan_of_the_right_kind() {
    for (task, kind) in [
        ("Paint the bathroom", "general"),
        ("Pack a lunch", "cooking"),
        ("Buy a desk lamp", "shopping"),
        ("Clean the shower", "cleaning"),
        ("Unpack the kitchen boxes", "general"),
        ("closet", "general"),
        ("taxes", "forms"),
        ("dentist", "appointment"),
        ("Fix the leaky sink", "fixing"),
        ("Text mom about Sunday", "message"),
        ("I need to make dinner", "cooking"),
        ("Cancel my gym membership", "cancel-return"),
        ("Find my keys", "finding"),
        ("Vacuum", "cleaning"),
        ("asdf", "general"),
    ] {
        for level in LEVELS {
            let p = planned(task, level);
            assert_eq!(p.kind, kind, "{task}");
            for s in &p.steps {
                let all = format!("{} {}", s.text, s.details.join(" "));
                assert!(!all.contains('{'), "{all}");
            }
        }
    }
    let p = planned("Fix the leaky sink", SupportLevel::Some);
    assert!(p.steps[0].text.contains("the leaky sink"));
    assert!(matches!(
        planner::plan("  ", SupportLevel::Some),
        Outcome::NeedsDetail { .. }
    ));
    let laundry = planned("Do the laundry", SupportLevel::Little);
    assert!(laundry
        .steps
        .iter()
        .flat_map(|s| &s.details)
        .any(|d| d.contains("detergent")));
}

#[test]
fn named_extras_are_kept() {
    let p = planned(
        "Organize my closet, including shoes and winter clothes",
        SupportLevel::Some,
    );
    let all: Vec<_> = p.steps.iter().map(|s| s.text.as_str()).collect();
    assert!(all.iter().any(|t| t.contains("shoes")));
    assert!(all.iter().any(|t| t.contains("winter clothes")));
}

#[test]
fn unknown_tasks_use_the_persons_own_parts() {
    let p = planner::plan_from_parts(
        "Paint the fence",
        &["sand it", " ", "paint it"],
        SupportLevel::Some,
    )
    .unwrap();
    assert_eq!(p.steps.len(), 2);
    assert!(planner::plan_from_parts("x", &[" "], SupportLevel::Some).is_none());
}

#[test]
fn relevance_check() {
    assert_eq!(
        relevance::check("Organize my closet", &["Wipe the stove", "Mop"]),
        Err(Problem::OffTopic)
    );
    assert!(matches!(
        relevance::check("Organize my closet", &["Gather supplies", "Open closet"]),
        Err(Problem::Filler(_))
    ));
    assert!(relevance::check("Organize my closet", &["Open the closet", "Sort shirts"]).is_ok());
}

struct Drifting;
impl InferenceBackend for Drifting {
    fn capability(&self) -> ai::Capability {
        ai::Capability::Ready {
            model: "test".into(),
        }
    }
    fn breakdown(&mut self, _: &str, _: SupportLevel) -> Result<Vec<String>, String> {
        Ok(vec!["Mop the floor".into(), "Feed the cat".into()])
    }
}

#[test]
fn model_output_is_gated() {
    assert_eq!(
        ai::checked_breakdown(&mut Drifting, "Organize photos", SupportLevel::Some),
        Err(ModelError::Rejected(Problem::OffTopic))
    );
    assert!(matches!(
        NoModel.capability(),
        ai::Capability::Unavailable { .. }
    ));
}

#[test]
fn tasks_dependencies_and_recurrence() {
    let today = Date::parse("2026-12-27").unwrap();
    let mut d = AppData::default();
    assert_eq!(d.add_task("  "), Err(TaskError::EmptyTitle));
    let a = d.add_task("Buy paint").unwrap();
    let b = d.add_task("Paint").unwrap();
    d.add_dependency(b, a).unwrap();
    assert_eq!(d.add_dependency(a, b), Err(TaskError::WouldLoop));
    assert_eq!(d.add_dependency(a, a), Err(TaskError::WouldLoop));
    assert_eq!(d.suggest(today).unwrap().id, a);
    d.task_mut(a).unwrap().repeat = Some(Repeat::EveryDays(7));
    d.task_mut(a).unwrap().due = Date::parse("2026-12-01");
    let next = d.complete(a, today).unwrap().unwrap();
    assert_eq!(d.task(next).unwrap().due.unwrap().iso(), "2026-12-29");
    assert_eq!(d.complete(a, today).unwrap(), None);
    d.delete_task(a).unwrap();
    assert!(!d.is_blocked(d.task(b).unwrap()));
}

#[test]
fn dates() {
    for z in [-800, -1, 0, 59, 11_016, 20_000, 60_000] {
        let (y, m, day) = Date(z).ymd();
        assert_eq!(Date::from_ymd(y, m, day), Some(Date(z)));
    }
    assert!(Date::parse("2027-02-29").is_none());
    assert!(Date::parse("2027-02-01-x").is_none());
    let jan = Date::parse("2027-01-31").unwrap();
    let rule = Repeat::Monthly { day: 31 };
    let feb = rule.next(jan, jan);
    assert_eq!(feb.iso(), "2027-02-28");
    assert_eq!(rule.next(feb, feb).iso(), "2027-03-31");
}

#[test]
fn focus_survives_sleep_and_keeps_progress() {
    let mut f = Focus::new(&[("a".into(), 5), ("b".into(), 1)]).unwrap();
    f.start(1_000);
    assert_eq!(f.remaining_seconds(121_000), 180);
    f.pause(121_000);
    assert_eq!(f.remaining_seconds(999_000), 180);
    f.add_time(60);
    assert_eq!(f.remaining_seconds(999_000), 240);
    f.complete(999_000);
    f.skip(999_000);
    assert_eq!(f.index(), 1);
    assert_eq!(f.steps[1].state, StepState::Skipped);
    f.previous(999_000);
    assert_eq!(f.done_count(), 1);
    assert!(Focus::new(&[]).is_none());
}

#[test]
fn room_reset_only_uses_observations() {
    let (all, visible) = room::plan(&[Seen::Dishes, Seen::Surface], SupportLevel::Lots);
    assert_eq!((all.len(), visible), (2, 1));
    assert!(room::plan(&[], SupportLevel::Some).0.is_empty());
}

#[test]
fn brain_dump_splits_thoughts() {
    assert_eq!(
        braindump::split("- milk\n\n[ ] email Sam; water plants"),
        ["milk", "email Sam", "water plants"]
    );
}

#[test]
fn backups_round_trip() {
    let mut d = AppData {
        support: SupportLevel::Lots,
        ..AppData::default()
    };
    let id = d.add_task("Quote \" slash \\ newline \n emoji 🧺").unwrap();
    let t = d.task_mut(id).unwrap();
    t.due = Date::parse("2027-01-05");
    t.repeat = Some(Repeat::Monthly { day: 5 });
    t.priority = 3;
    let rid = d.new_id();
    d.routines.push(Routine {
        id: rid,
        name: "Evening".into(),
        steps: vec![("Teeth".into(), 2)],
        runs: 4,
    });
    assert_eq!(store::import(&store::export(&d)).unwrap(), d);
}

#[test]
fn beta_backup_migrates() {
    let old = r#"{"tasks":[{"id":"ab-1","title":"Mail","created":1798329600000,"done":true,"estimate":"5 min"}],
      "support":"little","routines":[{"id":"x","name":"AM","steps":["Water"]}],"rooms":[],"completed":0}"#;
    let d = store::import(old).unwrap();
    assert_eq!(d.support, SupportLevel::Little);
    assert_eq!(d.tasks[0].minutes, Some(5));
    assert_eq!(d.tasks[0].completed.unwrap().iso(), "2026-12-27");
    assert_eq!(d.routines[0].steps, vec![("Water".to_string(), 3)]);
}

#[test]
fn bad_input_is_rejected_not_crashed() {
    for bad in [
        "",
        "{",
        "[1,",
        "\"\\u12",
        "\"\\ud800\\u0041\"",
        "{\"a\":1}x",
        "{}",
        r#"{"schema":99,"tasks":[]}"#,
        &"[".repeat(100_000),
    ] {
        assert!(store::import(bad).is_err());
    }
    assert_eq!(json::parse(r#""\ud83e\uddfa""#).unwrap().str(), Some("🧺"));
}

#[test]
fn saving_keeps_a_backup_and_never_clobbers_corrupt_data() {
    let dir = std::env::temp_dir().join(format!("unstuck-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("data.json");
    let mut d = store::load(&path).unwrap();
    d.add_task("one").unwrap();
    store::save(&path, &d).unwrap();
    d.add_task("two").unwrap();
    store::save(&path, &d).unwrap();
    assert_eq!(store::load(&path).unwrap().tasks.len(), 2);
    assert_eq!(
        store::load(&path.with_extension("bak"))
            .unwrap()
            .tasks
            .len(),
        1
    );
    std::fs::write(&path, "garbage").unwrap();
    assert!(store::load(&path).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}
