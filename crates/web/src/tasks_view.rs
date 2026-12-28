use crate::{platform, today, App};
use leptos::prelude::*;
use unstuck_core::date::{Date, Repeat};
use unstuck_core::model::Task;

#[component]
pub fn Tasks() -> impl IntoView {
    let app = expect_context::<App>();
    let new = RwSignal::new(String::new());
    let editing = RwSignal::new(None::<u64>);
    let add = move |_| {
        let title = new.get_untracked();
        app.data.update(|d| {
            let _ = d.add_task(&title);
        });
        new.set(String::new());
    };
    let list = move || {
        let mut tasks = app.data.with(|d| d.tasks.clone());
        // Open first, then by date, priority and age.
        tasks.sort_by_key(|t| {
            (
                t.completed.is_some(),
                t.due.map_or(i64::MAX, |d| d.0),
                3 - t.priority.min(3),
                t.id,
            )
        });
        tasks
    };
    view! {
        <h1>"Tasks"</h1>
        <div class="row">
            <input class="grow" aria-label="New task" placeholder="Add a task"
                prop:value=move || new.get() on:input=move |ev| new.set(event_target_value(&ev))/>
            <button class="primary" on:click=add>"Add"</button>
        </div>
        {move || {
            let tasks = list();
            if tasks.is_empty() {
                return view! { <p class="muted">"Nothing here yet."</p> }.into_any();
            }
            tasks.into_iter().map(|t| {
                if editing.get() == Some(t.id) {
                    view! { <Editor task=t editing/> }.into_any()
                } else {
                    view! { <Row task=t editing/> }.into_any()
                }
            }).collect_view().into_any()
        }}
    }
}

#[component]
fn Row(task: Task, editing: RwSignal<Option<u64>>) -> impl IntoView {
    let app = expect_context::<App>();
    let id = task.id;
    let done = task.completed.is_some();
    let blocked = app.data.with_untracked(|d| d.is_blocked(&task));
    let mut meta = Vec::new();
    if let Some(d) = task.due {
        meta.push(format!("due {}", d.iso()));
    }
    if let Some(m) = task.minutes {
        meta.push(format!("{m} min"));
    }
    if task.repeat.is_some() {
        meta.push("repeats".into());
    }
    if !task.category.is_empty() {
        meta.push(task.category.clone());
    }
    if blocked {
        meta.push("waiting on another task".into());
    }
    let title = task.title.clone();
    view! {
        <div class="item" class:done=done>
            <input type="checkbox" aria-label=format!("Complete {}", task.title) prop:checked=done
                on:change=move |ev| {
                    let checked = event_target_checked(&ev);
                    app.data.update(|d| {
                        if checked {
                            let _ = d.complete(id, today());
                        } else if let Some(t) = d.task_mut(id) {
                            t.completed = None;
                        }
                    });
                }/>
            <div class="grow">{task.title.clone()}<small>{meta.join(" \u{b7} ")}</small></div>
            {(!done).then(|| view! { <button on:click=move |_| app.break_down(&title, Some(id))>"Start"</button> })}
            <button on:click=move |_| editing.set(Some(id))>"Edit"</button>
        </div>
    }
}

#[component]
fn Editor(task: Task, editing: RwSignal<Option<u64>>) -> impl IntoView {
    let app = expect_context::<App>();
    let id = task.id;
    let title = RwSignal::new(task.title.clone());
    let category = RwSignal::new(task.category.clone());
    let priority = RwSignal::new(task.priority.to_string());
    let due = RwSignal::new(task.due.map(Date::iso).unwrap_or_default());
    let minutes = RwSignal::new(task.minutes.map(|m| m.to_string()).unwrap_or_default());
    let original_repeat = task.repeat;
    let repeat = RwSignal::new(
        match task.repeat {
            None => "none",
            Some(Repeat::EveryDays(1)) => "daily",
            Some(Repeat::EveryDays(7)) => "weekly",
            Some(Repeat::Monthly { .. }) => "monthly",
            Some(_) => "keep",
        }
        .to_string(),
    );
    let after = RwSignal::new(
        task.depends_on
            .first()
            .map(u64::to_string)
            .unwrap_or_default(),
    );
    let others: Vec<(u64, String)> = app.data.with_untracked(|d| {
        d.tasks
            .iter()
            .filter(|t| t.id != id && t.completed.is_none())
            .map(|t| (t.id, t.title.clone()))
            .collect()
    });

    let save = move |_| {
        let mut looped = false;
        app.data.update(|d| {
            let due = Date::parse(&due.get_untracked());
            if let Some(t) = d.task_mut(id) {
                let name = title.get_untracked().trim().to_string();
                if !name.is_empty() {
                    t.title = name;
                }
                t.category = category.get_untracked().trim().to_string();
                t.priority = priority.get_untracked().parse().unwrap_or(0);
                t.due = due;
                t.minutes = minutes.get_untracked().parse().ok().filter(|m| *m > 0);
                t.repeat = match repeat.get_untracked().as_str() {
                    "daily" => Some(Repeat::EveryDays(1)),
                    "weekly" => Some(Repeat::EveryDays(7)),
                    "monthly" => Some(Repeat::Monthly {
                        day: due.unwrap_or_else(today).ymd().2,
                    }),
                    "keep" => original_repeat,
                    _ => None,
                };
                t.depends_on.clear();
            }
            if let Ok(on) = after.get_untracked().parse() {
                looped = d.add_dependency(id, on).is_err();
            }
        });
        if looped {
            app.say("Those two tasks would wait on each other, so that link was left out.");
        }
        editing.set(None);
    };

    let field = |label: &'static str, kind: &'static str, value: RwSignal<String>| {
        view! {
            <label>{label}
                <input type=kind prop:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev))/>
            </label>
        }
    };

    view! {
        <section class="card">
            {field("Task", "text", title)}
            {field("Category", "text", category)}
            {field("Due date", "date", due)}
            {field("Minutes (estimate)", "number", minutes)}
            <label>"Priority"
                <select prop:value=move || priority.get() on:change=move |ev| priority.set(event_target_value(&ev))>
                    <option value="0">"Not set"</option><option value="1">"Low"</option>
                    <option value="2">"Medium"</option><option value="3">"High"</option>
                </select>
            </label>
            <label>"Repeats"
                <select prop:value=move || repeat.get() on:change=move |ev| repeat.set(event_target_value(&ev))>
                    <option value="none">"No"</option><option value="daily">"Daily"</option>
                    <option value="weekly">"Weekly"</option><option value="monthly">"Monthly"</option>
                    <option value="keep">"Custom (keep)"</option>
                </select>
            </label>
            <label>"Do after"
                <select on:change=move |ev| after.set(event_target_value(&ev))>
                    <option value="">"Nothing"</option>
                    {others.into_iter().map(|(other, name)| {
                        let value = other.to_string();
                        let selected = after.get_untracked() == value;
                        view! { <option value=value selected=selected>{name}</option> }
                    }).collect_view()}
                </select>
            </label>
            <div class="row">
                <button class="primary" on:click=save>"Save"</button>
                <button on:click=move |_| editing.set(None)>"Cancel"</button>
                <button class="danger" on:click=move |_| {
                    if platform::ask("Delete this task?") {
                        app.data.update(|d| { let _ = d.delete_task(id); });
                        editing.set(None);
                    }
                }>"Delete"</button>
            </div>
        </section>
    }
}
