use unstuck_core::room::Seen;
use unstuck_core::vision::{findings, labels, parse, Detection};

fn det(label: &str, score: f64, b: [f64; 4]) -> Detection {
    Detection {
        label: label.into(),
        score,
        x0: b[0],
        y0: b[1],
        x1: b[2],
        y1: b[3],
    }
}

#[test]
fn actions_name_what_was_seen_and_where() {
    let found = findings(&[
        det("a coffee table", 0.5, [0.5, 0.5, 0.9, 0.8]),
        det("a cup", 0.4, [0.6, 0.6, 0.65, 0.65]),
        det("clothes", 0.3, [0.05, 0.6, 0.2, 0.7]),
    ]);
    let text: Vec<String> = found.iter().map(|f| f.action()).collect();
    assert_eq!(
        text,
        [
            "Take the cups on or by the coffee table to the kitchen.",
            "Pick up the clothes on the left: hamper or put away.",
        ]
    );
}

#[test]
fn ignores_weak_huge_duplicate_and_pet_boxes() {
    let found = findings(&[
        det("a cup", 0.02, [0.1, 0.1, 0.2, 0.2]),
        det("a bag", 0.9, [0.0, 0.0, 1.0, 1.0]),
        det("a cat", 0.6, [0.4, 0.4, 0.6, 0.6]),
        det("clothes", 0.3, [0.4, 0.4, 0.6, 0.6]),
        det("a blanket", 0.5, [0.7, 0.7, 0.9, 0.9]),
        det("clothes", 0.2, [0.7, 0.7, 0.9, 0.9]),
    ]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, Seen::Bedding);
}

#[test]
fn reads_model_output() {
    let d = parse(r#"[{"score":0.2,"label":"a cup","box":{"xmin":-0.1,"ymin":0,"xmax":0.5,"ymax":2}},{"bad":1}]"#).unwrap();
    assert_eq!(d, [det("a cup", 0.2, [0.0, 0.0, 0.5, 1.0])]);
    assert!(parse("nope").is_err());
    assert!(labels().contains(&"a dog"));
}

#[test]
fn answers_become_hints_and_furniture_is_ignored() {
    let hints =
        unstuck_core::vision::answer_hints("Desk, printer, chair, boxes, papers, shoes. A box.");
    assert_eq!(
        hints,
        [
            (Seen::OutOfPlace, "box, paper".to_string()),
            (Seen::Clothes, "shoe".to_string()),
        ]
    );
}

#[test]
fn the_plan_keeps_every_job_and_puts_seen_ones_first() {
    let plan = unstuck_core::room::jobs(&[(Seen::Bedding, "blanket".into())]);
    assert_eq!(plan.len(), 6);
    assert_eq!(
        (plan[0].title.as_str(), plan[0].hint.as_str()),
        ("Soft things", "blanket")
    );
    assert!(plan[1..].iter().all(|j| j.hint.is_empty()));
}
