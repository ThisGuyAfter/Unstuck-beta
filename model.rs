//! Tasks, routines and everything that gets saved.

use crate::date::{Date, Repeat};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SupportLevel {
    Lots,
    #[default]
    Some,
    Little,
}

impl SupportLevel {
    pub fn key(self) -> &'static str {
        match self {
            SupportLevel::Lots => "lots",
            SupportLevel::Some => "some",
            SupportLevel::Little => "little",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        [Self::Lots, Self::Some, Self::Little]
            .into_iter()
            .find(|v| v.key() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub note: String,
    pub category: String,
    /// 0 = unset, 1 = low, 2 = medium, 3 = high.
    pub priority: u8,
    pub due: Option<Date>,
    pub repeat: Option<Repeat>,
    pub minutes: Option<u32>,
    pub depends_on: Vec<u64>,
    pub completed: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Routine {
    pub id: u64,
    pub name: String,
    pub steps: Vec<(String, u32)>,
    pub runs: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AppData {
    pub support: SupportLevel,
    pub tasks: Vec<Task>,
    pub routines: Vec<Routine>,
    pub next_id: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TaskError {
    EmptyTitle,
    NotFound,
    WouldLoop,
}

impl AppData {
    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub fn add_task(&mut self, title: &str) -> Result<u64, TaskError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        let id = self.new_id();
        self.tasks.push(Task {
            id,
            title: title.to_string(),
            ..Task::default()
        });
        Ok(id)
    }

    pub fn task(&self, id: u64) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    pub fn task_mut(&mut self, id: u64) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }

    pub fn delete_task(&mut self, id: u64) -> Result<(), TaskError> {
        self.task(id).ok_or(TaskError::NotFound)?;
        self.tasks.retain(|t| t.id != id);
        for t in &mut self.tasks {
            t.depends_on.retain(|d| *d != id);
        }
        Ok(())
    }

    /// Completing a repeating task also creates its next occurrence.
    pub fn complete(&mut self, id: u64, today: Date) -> Result<Option<u64>, TaskError> {
        let task = self.task_mut(id).ok_or(TaskError::NotFound)?;
        if task.completed.is_some() {
            return Ok(None);
        }
        task.completed = Some(today);
        let copy = task.clone();
        let Some(repeat) = copy.repeat else {
            return Ok(None);
        };
        let new_id = self.new_id();
        let due = repeat.next(copy.due.unwrap_or(today), today);
        self.tasks.push(Task {
            id: new_id,
            due: Some(due),
            completed: None,
            ..copy
        });
        Ok(Some(new_id))
    }

    fn reaches(&self, from: u64, target: u64) -> bool {
        let mut stack = vec![from];
        let mut seen = Vec::new();
        while let Some(id) = stack.pop() {
            if id == target {
                return true;
            }
            if !seen.contains(&id) {
                seen.push(id);
                stack.extend(
                    self.task(id)
                        .into_iter()
                        .flat_map(|t| t.depends_on.iter().copied()),
                );
            }
        }
        false
    }

    pub fn add_dependency(&mut self, id: u64, on: u64) -> Result<(), TaskError> {
        if self.task(id).is_none() || self.task(on).is_none() {
            return Err(TaskError::NotFound);
        }
        if self.reaches(on, id) {
            return Err(TaskError::WouldLoop);
        }
        let task = self.task_mut(id).ok_or(TaskError::NotFound)?;
        if !task.depends_on.contains(&on) {
            task.depends_on.push(on);
        }
        Ok(())
    }

    pub fn is_blocked(&self, t: &Task) -> bool {
        t.depends_on
            .iter()
            .any(|d| self.task(*d).is_some_and(|d| d.completed.is_none()))
    }

    /// One gentle suggestion: unblocked, then due soonest, then priority,
    /// then shortest (easier to start).
    pub fn suggest(&self, today: Date) -> Option<&Task> {
        self.tasks
            .iter()
            .filter(|t| t.completed.is_none() && !self.is_blocked(t))
            .min_by_key(|t| {
                (
                    t.due.map_or(i64::MAX, |d| d.0.max(today.0)),
                    u8::MAX - t.priority,
                    t.minutes.unwrap_or(u32::MAX),
                    t.id,
                )
            })
    }
}
