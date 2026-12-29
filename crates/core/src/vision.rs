//! Turns object detections from a local vision model into room findings and
//! actions. Only things the model reported are mentioned.

use crate::json::{self, Value};
use crate::room::Seen;

#[derive(Debug, Clone, PartialEq)]
pub struct Detection {
    pub label: String,
    pub score: f64,
    /// Fractions of the picture, 0 to 1.
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub kind: Seen,
    /// Plain names, for example "cup" and "bottle".
    pub names: Vec<String>,
    pub places: Vec<String>,
    pub items: Vec<Detection>,
}

/// Label asked of the model, plain name, and what kind of job it is.
const ITEMS: &[(&str, &str, Seen)] = &[
    ("trash", "rubbish", Seen::Rubbish),
    ("a food wrapper", "wrappers", Seen::Rubbish),
    ("a cup", "cups", Seen::Dishes),
    ("a plate", "plates", Seen::Dishes),
    ("a bowl", "bowls", Seen::Dishes),
    ("a bottle", "bottles", Seen::Dishes),
    ("clothes", "clothes", Seen::Clothes),
    ("shoes", "shoes", Seen::Clothes),
    ("papers", "papers", Seen::Papers),
    ("a book", "books", Seen::Papers),
    ("a cardboard box", "box", Seen::OutOfPlace),
    ("a bag", "bag", Seen::OutOfPlace),
    ("a toy", "toys", Seen::OutOfPlace),
    ("a blanket", "blanket", Seen::Bedding),
    ("a pillow", "cushions", Seen::Bedding),
];

/// Furniture is only used to say where something is.
const FURNITURE: &[(&str, &str)] = &[
    ("a coffee table", "coffee table"),
    ("a table", "table"),
    ("a desk", "desk"),
    ("a kitchen counter", "counter"),
    ("a sofa", "sofa"),
    ("a chair", "chair"),
    ("a bed", "bed"),
];

/// Pets are detected so they are never counted as clutter.
const PETS: &[&str] = &["a cat", "a dog"];

/// Every label the model should look for.
pub fn labels() -> Vec<&'static str> {
    ITEMS
        .iter()
        .map(|x| x.0)
        .chain(FURNITURE.iter().map(|x| x.0))
        .chain(PETS.iter().copied())
        .collect()
}

pub const MIN_SCORE: f64 = 0.1;

pub fn parse(text: &str) -> Result<Vec<Detection>, String> {
    let value = json::parse(text)?;
    let num = |v: &Value, k: &str| match v.get(k) {
        Some(Value::Num(n)) if n.is_finite() => Some(*n),
        _ => None,
    };
    Ok(value
        .arr()
        .iter()
        .filter_map(|d| {
            let b = d.get("box")?;
            Some(Detection {
                label: d.get("label")?.str()?.to_string(),
                score: num(d, "score")?,
                x0: num(b, "xmin")?.clamp(0.0, 1.0),
                y0: num(b, "ymin")?.clamp(0.0, 1.0),
                x1: num(b, "xmax")?.clamp(0.0, 1.0),
                y1: num(b, "ymax")?.clamp(0.0, 1.0),
            })
        })
        .collect())
}

fn area(d: &Detection) -> f64 {
    (d.x1 - d.x0).max(0.0) * (d.y1 - d.y0).max(0.0)
}

fn overlap(a: &Detection, b: &Detection) -> f64 {
    let w = (a.x1.min(b.x1) - a.x0.max(b.x0)).max(0.0);
    let h = (a.y1.min(b.y1) - a.y0.max(b.y0)).max(0.0);
    let inter = w * h;
    let union = area(a) + area(b) - inter;
    if union > 0.0 {
        inter / union
    } else {
        0.0
    }
}

fn place(d: &Detection, furniture: &[(&str, &Detection)]) -> String {
    let (cx, cy) = ((d.x0 + d.x1) / 2.0, (d.y0 + d.y1) / 2.0);
    // The smallest piece of furniture around the item's centre wins.
    let holder = furniture
        .iter()
        .filter(|(_, f)| cx >= f.x0 && cx <= f.x1 && cy >= f.y0 && cy <= f.y1 && area(f) > area(d))
        .min_by(|a, b| area(a.1).total_cmp(&area(b.1)));
    match holder {
        Some((name, _)) => format!("on or by the {name}"),
        None if cx < 0.34 => "on the left".into(),
        None if cx > 0.66 => "on the right".into(),
        None => "in the middle".into(),
    }
}

pub fn findings(detections: &[Detection]) -> Vec<Finding> {
    let mut good: Vec<&Detection> = detections.iter().filter(|d| d.score >= MIN_SCORE).collect();
    good.sort_by(|a, b| b.score.total_cmp(&a.score));
    let furniture: Vec<(&str, &Detection)> = good
        .iter()
        .filter(|d| d.score >= 0.25)
        .filter_map(|d| FURNITURE.iter().find(|f| f.0 == d.label).map(|f| (f.1, *d)))
        .collect();
    let pets: Vec<&Detection> = good
        .iter()
        .filter(|d| PETS.contains(&d.label.as_str()))
        .copied()
        .collect();

    let mut kept: Vec<(&Detection, &str, Seen)> = Vec::new();
    for d in &good {
        let Some(&(_, name, kind)) = ITEMS.iter().find(|i| i.0 == d.label) else {
            continue;
        };
        // A "cup" filling half the room is a mistake, as is a second box on the same thing.
        if area(d) > 0.4
            || pets.iter().any(|p| overlap(p, d) > 0.4)
            || kept.iter().any(|k| overlap(k.0, d) > 0.5)
        {
            continue;
        }
        kept.push((d, name, kind));
    }

    let order = [
        Seen::Rubbish,
        Seen::Dishes,
        Seen::Clothes,
        Seen::Papers,
        Seen::OutOfPlace,
        Seen::Bedding,
    ];
    order
        .into_iter()
        .filter_map(|kind| {
            let mine: Vec<_> = kept.iter().filter(|k| k.2 == kind).collect();
            if mine.is_empty() {
                return None;
            }
            let mut names: Vec<String> = Vec::new();
            let mut places: Vec<String> = Vec::new();
            for (d, name, _) in mine.iter().map(|k| **k) {
                if !names.iter().any(|n| n == name) {
                    names.push(name.to_string());
                }
                let p = place(d, &furniture);
                if !places.contains(&p) {
                    places.push(p);
                }
            }
            places.truncate(3);
            Some(Finding {
                kind,
                names,
                places,
                items: mine.iter().map(|k| k.0.clone()).collect(),
            })
        })
        .collect()
}

fn list(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [start @ .., last] => format!("{} and {last}", start.join(", ")),
    }
}

impl Finding {
    /// Short form for a hint, such as "cushions on or by the sofa".
    pub fn hint(&self) -> String {
        format!("{} {}", list(&self.names), list(&self.places))
    }

    pub fn action(&self) -> String {
        let what = list(&self.names);
        let at = list(&self.places);
        match self.kind {
            Seen::Rubbish => format!("Bin the {what} {at}."),
            Seen::Dishes => format!("Take the {what} {at} to the kitchen."),
            Seen::Clothes => format!("Pick up the {what} {at}: hamper or put away."),
            Seen::Papers => format!("Stack the {what} {at} in one place."),
            Seen::OutOfPlace => {
                format!("Check the {what} {at}; move anything that lives elsewhere.")
            }
            Seen::Bedding => format!("Fold or straighten the {what} {at}."),
            Seen::Surface => format!("Clear the {what} {at}."),
        }
    }
}

/// Loose things a free-text model answer may name. Anything else, such as
/// furniture, is ignored.
const WORDS: &[(&str, Seen)] = &[
    ("trash", Seen::Rubbish),
    ("rubbish", Seen::Rubbish),
    ("garbage", Seen::Rubbish),
    ("wrapper", Seen::Rubbish),
    ("cup", Seen::Dishes),
    ("mug", Seen::Dishes),
    ("plate", Seen::Dishes),
    ("bowl", Seen::Dishes),
    ("bottle", Seen::Dishes),
    ("dish", Seen::Dishes),
    ("cans", Seen::Dishes),
    ("clothes", Seen::Clothes),
    ("clothing", Seen::Clothes),
    ("shirt", Seen::Clothes),
    ("shoe", Seen::Clothes),
    ("sock", Seen::Clothes),
    ("jacket", Seen::Clothes),
    ("coat", Seen::Clothes),
    ("towel", Seen::Clothes),
    ("paper", Seen::OutOfPlace),
    ("book", Seen::OutOfPlace),
    ("magazine", Seen::OutOfPlace),
    ("mail", Seen::OutOfPlace),
    ("box", Seen::OutOfPlace),
    ("bag", Seen::OutOfPlace),
    ("backpack", Seen::OutOfPlace),
    ("suitcase", Seen::OutOfPlace),
    ("toy", Seen::OutOfPlace),
    ("cable", Seen::OutOfPlace),
    ("cord", Seen::OutOfPlace),
    ("guitar", Seen::OutOfPlace),
    ("remote", Seen::OutOfPlace),
    ("headphones", Seen::OutOfPlace),
    ("blanket", Seen::Bedding),
    ("pillow", Seen::Bedding),
    ("cushion", Seen::Bedding),
];

/// Picks known loose items out of an answer, as one hint per kind.
pub fn answer_hints(answer: &str) -> Vec<(Seen, String)> {
    let mut found: Vec<(Seen, Vec<&str>)> = Vec::new();
    for token in crate::intent::tokenize(answer) {
        let singular = [token.strip_suffix("es"), token.strip_suffix('s')];
        let Some(&(word, kind)) = WORDS
            .iter()
            .find(|w| w.0 == token || singular.contains(&Some(w.0)))
        else {
            continue;
        };
        match found.iter_mut().find(|f| f.0 == kind) {
            Some(f) if !f.1.contains(&word) => f.1.push(word),
            Some(_) => {}
            None => found.push((kind, vec![word])),
        }
    }
    found
        .into_iter()
        .map(|(kind, words)| (kind, words.join(", ")))
        .collect()
}
