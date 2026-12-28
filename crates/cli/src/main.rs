//! A terminal harness for trying the core before the web and desktop apps exist.

use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};
use unstuck_core::date::Date;
use unstuck_core::model::SupportLevel;
use unstuck_core::planner::{self, Outcome};
use unstuck_core::{braindump, store};

const USAGE: &str = "usage:
  unstuck plan \"Organize my closet\" [lots|some|little]
  unstuck add \"Call the dentist\"
  unstuck dump \"milk; email Sam; water plants\"
  unstuck list | next
  unstuck done <id>
  unstuck import <beta-backup.json>
  unstuck export
Data is kept in ./unstuck-data.json";

fn today() -> Date {
    // UTC day; the apps will pass the local date.
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    Date((secs / 86_400) as i64)
}

fn run(args: &[String]) -> Result<(), String> {
    let path = Path::new("unstuck-data.json");
    let load = || store::load(path).map_err(|e| format!("could not read {}: {e}", path.display()));
    let save = |d| store::save(path, d).map_err(|e| format!("could not save: {e}"));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["plan", task, rest @ ..] => {
            let support = match rest {
                [] => load()?.support,
                [level] => {
                    SupportLevel::parse(level).ok_or("support must be lots, some or little")?
                }
                _ => return Err(USAGE.into()),
            };
            match planner::plan(task, support) {
                Outcome::NeedsDetail { question, .. } => println!("{question}"),
                Outcome::Planned(p) => {
                    println!(
                        "{} (about {} min, a guess, not a deadline)",
                        p.original,
                        p.total_minutes()
                    );
                    for (i, s) in p.steps.iter().enumerate() {
                        println!("{}. {} [{} min]", i + 1, s.text, s.minutes);
                        for d in &s.details {
                            println!("     - {d}");
                        }
                    }
                }
            }
        }
        ["add", title] => {
            let mut d = load()?;
            let id = d.add_task(title).map_err(|_| "a task needs a title")?;
            save(&d)?;
            println!("saved as {id}");
        }
        ["dump", text] => {
            let mut d = load()?;
            let items = braindump::split(text);
            for item in &items {
                d.add_task(item).map_err(|_| "empty thought")?;
            }
            save(&d)?;
            println!("saved {} thoughts", items.len());
        }
        ["list"] => {
            for t in load()?.tasks {
                let mark = if t.completed.is_some() { "x" } else { " " };
                println!("[{mark}] {} {}", t.id, t.title);
            }
        }
        ["next"] => match load()?.suggest(today()) {
            Some(t) => println!("{} {}", t.id, t.title),
            None => println!("Nothing waiting."),
        },
        ["done", id] => {
            let mut d = load()?;
            let id = id.parse().map_err(|_| "id must be a number")?;
            d.complete(id, today())
                .map_err(|_| "no task with that id")?;
            save(&d)?;
            println!("done");
        }
        ["import", file] => {
            let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            let d = store::import(&text)?;
            save(&d)?;
            println!(
                "imported {} tasks, {} routines",
                d.tasks.len(),
                d.routines.len()
            );
        }
        ["export"] => println!("{}", store::export(&load()?)),
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
