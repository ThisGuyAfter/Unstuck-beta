//! Versioned save format, Beta 0.3 import, and safe file writes.

use crate::date::{Date, Repeat};
use crate::json::{self, Value};
use crate::model::{AppData, Routine, SupportLevel, Task};
use std::collections::BTreeMap;
use std::{fs, io, path::Path};

pub const SCHEMA: u64 = 1;

fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Obj(
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect::<BTreeMap<_, _>>(),
    )
}
fn s(v: &str) -> Value {
    Value::Str(v.to_string())
}
fn n(v: u64) -> Value {
    Value::Num(v as f64)
}
fn opt<T>(v: Option<T>, f: impl Fn(T) -> Value) -> Value {
    v.map_or(Value::Null, f)
}

pub fn export(data: &AppData) -> String {
    let tasks = data.tasks.iter().map(|t| {
        obj(vec![
            ("id", n(t.id)),
            ("title", s(&t.title)),
            ("note", s(&t.note)),
            ("category", s(&t.category)),
            ("priority", n(t.priority.into())),
            ("due", opt(t.due, |d| s(&d.iso()))),
            (
                "everyDays",
                match t.repeat {
                    Some(Repeat::EveryDays(d)) => n(d.into()),
                    _ => Value::Null,
                },
            ),
            (
                "monthDay",
                match t.repeat {
                    Some(Repeat::Monthly { day }) => n(day.into()),
                    _ => Value::Null,
                },
            ),
            ("minutes", opt(t.minutes, |m| n(m.into()))),
            (
                "dependsOn",
                Value::Arr(t.depends_on.iter().map(|d| n(*d)).collect()),
            ),
            ("completed", opt(t.completed, |d| s(&d.iso()))),
        ])
    });
    let routines = data.routines.iter().map(|r| {
        let steps = r
            .steps
            .iter()
            .map(|(t, m)| obj(vec![("text", s(t)), ("minutes", n((*m).into()))]));
        obj(vec![
            ("id", n(r.id)),
            ("name", s(&r.name)),
            ("runs", n(r.runs.into())),
            ("steps", Value::Arr(steps.collect())),
        ])
    });
    obj(vec![
        ("schema", n(SCHEMA)),
        ("support", s(data.support.key())),
        ("nextId", n(data.next_id)),
        ("tasks", Value::Arr(tasks.collect())),
        ("routines", Value::Arr(routines.collect())),
    ])
    .write()
}

/// Accepts the current format or a Beta 0.3 backup (which has no `schema`).
pub fn import(text: &str) -> Result<AppData, String> {
    let v = json::parse(text)?;
    let schema = match v.get("schema") {
        None => 0,
        Some(x) => x.uint().ok_or("invalid schema number")?,
    };
    if schema > SCHEMA {
        return Err("this backup is from a newer version of Unstuck".into());
    }
    if !matches!(v.get("tasks"), Some(Value::Arr(_))) {
        return Err("not an Unstuck backup: no task list".into());
    }
    let mut data = AppData {
        support: v
            .get("support")
            .and_then(Value::str)
            .and_then(SupportLevel::parse)
            .unwrap_or_default(),
        next_id: v.get("nextId").and_then(Value::uint).unwrap_or(0),
        ..AppData::default()
    };
    let text_of = |v: &Value, k: &str| v.get(k).and_then(Value::str).unwrap_or("").to_string();
    let small = |v: &Value, k: &str| {
        v.get(k)
            .and_then(Value::uint)
            .and_then(|x| u32::try_from(x).ok())
            .filter(|x| *x <= 100_000)
    };
    let date = |v: &Value, k: &str| v.get(k).and_then(Value::str).and_then(Date::parse);

    for t in v.get("tasks").map_or(&[][..], Value::arr) {
        let title = text_of(t, "title");
        if title.trim().is_empty() {
            continue;
        }
        let mut task = Task {
            title,
            note: text_of(t, "note"),
            ..Task::default()
        };
        if schema == 0 {
            // Beta ids were UUID strings, so tasks get fresh numbers.
            task.id = data.new_id();
            task.category = text_of(t, "parent");
            task.minutes = t
                .get("estimate")
                .and_then(Value::str)
                .and_then(|e| e.split_whitespace().next()?.parse().ok());
            if t.get("done") == Some(&Value::Bool(true)) {
                let ms = t
                    .get("completedAt")
                    .or(t.get("created"))
                    .and_then(Value::uint)
                    .unwrap_or(0);
                task.completed = Some(Date((ms / 86_400_000) as i64));
            }
        } else {
            task.id = t
                .get("id")
                .and_then(Value::uint)
                .ok_or("task without an id")?;
            task.category = text_of(t, "category");
            task.priority = small(t, "priority").unwrap_or(0).min(3) as u8;
            task.due = date(t, "due");
            task.completed = date(t, "completed");
            task.minutes = small(t, "minutes");
            task.repeat = small(t, "everyDays")
                .map(Repeat::EveryDays)
                .or(small(t, "monthDay").map(|day| Repeat::Monthly { day }));
            task.depends_on = t
                .get("dependsOn")
                .map_or(&[][..], Value::arr)
                .iter()
                .filter_map(Value::uint)
                .collect();
        }
        if data.task(task.id).is_some() {
            return Err("duplicate task id".into());
        }
        data.next_id = data.next_id.max(task.id);
        data.tasks.push(task);
    }
    for r in v.get("routines").map_or(&[][..], Value::arr) {
        let id = if schema == 0 {
            data.new_id()
        } else {
            r.get("id")
                .and_then(Value::uint)
                .ok_or("routine without an id")?
        };
        let steps = r
            .get("steps")
            .map_or(&[][..], Value::arr)
            .iter()
            .filter_map(|x| match x.str() {
                Some(t) => Some((t.to_string(), 3)),
                None => Some((
                    x.get("text")?.str()?.to_string(),
                    small(x, "minutes").unwrap_or(3),
                )),
            })
            .collect();
        data.next_id = data.next_id.max(id);
        data.routines.push(Routine {
            id,
            name: text_of(r, "name"),
            steps,
            runs: small(r, "runs").unwrap_or(0),
        });
    }
    Ok(data)
}

/// A missing file is a fresh start. An unreadable one is an error, so it is
/// never silently overwritten with empty data.
pub fn load(path: &Path) -> io::Result<AppData> {
    match fs::read_to_string(path) {
        Ok(text) => import(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(AppData::default()),
        Err(e) => Err(e),
    }
}

/// Writes to a temporary file, keeps the previous version as `.bak`, then renames.
pub fn save(path: &Path, data: &AppData) -> io::Result<()> {
    use io::Write;
    let tmp = path.with_extension("tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(export(data).as_bytes())?;
    f.sync_all()?;
    if path.exists() {
        fs::copy(path, path.with_extension("bak"))?;
    }
    fs::rename(tmp, path)
}
