use crate::stuck_view::BARRIERS;
use crate::{platform, today, App, FocusSpec, Screen};
use leptos::prelude::*;
use leptos::task::spawn_local;
use unstuck_core::ai::{Capability, InferenceBackend, NoModel};
use unstuck_core::model::{AppData, Routine, SupportLevel};
use unstuck_core::{braindump, store};

pub const LEVELS: [(SupportLevel, &str, &str); 3] = [
    (
        SupportLevel::Lots,
        "Lots of help",
        "Tiny steps, one at a time",
    ),
    (SupportLevel::Some, "Some help", "Clear steps in order"),
    (SupportLevel::Little, "A little help", "Bigger chunks"),
];

#[component]
pub fn Home() -> impl IntoView {
    let app = expect_context::<App>();
    let text = RwSignal::new(String::new());
    let low_energy = RwSignal::new(false);

    let capture = move || {
        let items = braindump::split(&text.get_untracked());
        if items.is_empty() {
            return;
        }
        app.data.update(|d| {
            for item in &items {
                let _ = d.add_task(item);
            }
        });
        text.set(String::new());
        app.say(if items.len() == 1 {
            "Saved.".to_string()
        } else {
            format!("Saved {} thoughts.", items.len())
        });
    };

    let suggestion = move || {
        app.data.with(|d| {
            let task = if low_energy.get() {
                d.tasks
                    .iter()
                    .filter(|t| t.completed.is_none() && !d.is_blocked(t))
                    .min_by_key(|t| (t.minutes.unwrap_or(u32::MAX), t.id))
            } else {
                d.suggest(today())
            };
            task.map(|t| (t.id, t.title.clone()))
        })
    };

    view! {
        <h1>"What's in the way?"</h1>
        <div class="barriers">
            {BARRIERS.into_iter().map(|(barrier, name)| view! {
                <button on:click=move |_| app.show(Screen::Stuck(barrier))>{name}</button>
            }).collect_view()}
        </div>
        <section class="card">
            <label for="dump">"Get it out of your head"</label>
            <textarea id="dump" rows="3" placeholder="One thought per line. No sorting needed."
                prop:value=move || text.get()
                on:input=move |ev| text.set(event_target_value(&ev))></textarea>
            <div class="row">
                <button class="primary" on:click=move |_| capture()>"Save"</button>
                <button on:click=move |_| app.break_down(&text.get_untracked(), None)>"Break it down"</button>
            </div>
        </section>

        <section class="card accent">
            <h2>"A next step"</h2>
            {move || match suggestion() {
                None => view! { <p class="muted">"Nothing waiting. That is fine."</p> }.into_any(),
                Some((id, title)) => {
                    let start = title.clone();
                    view! {
                        <p class="big">{title}</p>
                        <button class="primary" on:click=move |_| app.break_down(&start, Some(id))>"Help me start"</button>
                    }.into_any()
                }
            }}
            <label class="check">
                <input type="checkbox" prop:checked=move || low_energy.get()
                    on:change=move |ev| low_energy.set(event_target_checked(&ev))/>
                "Low energy: suggest the shortest thing"
            </label>
        </section>

        <h2>"Today"</h2>
        {move || app.data.with(|d| {
            let now = today();
            let done = d.tasks.iter().filter(|t| t.completed == Some(now)).count();
            let due: Vec<_> = d.tasks.iter()
                .filter(|t| t.completed.is_none() && t.due.is_some_and(|x| x <= now))
                .map(|t| (t.id, t.title.clone()))
                .collect();
            let note = match (due.len(), done) {
                (0, 0) => "Nothing is due today.".to_string(),
                (0, n) => format!("Nothing else is due. {n} done today."),
                (w, n) => format!("{w} waiting, {n} done today."),
            };
            view! {
                <p class="muted">{note}</p>
                {due.into_iter().take(5).map(|(id, title)| view! {
                    <div class="item">
                        <input type="checkbox" aria-label=format!("Complete {title}")
                            on:change=move |_| app.data.update(|d| { let _ = d.complete(id, today()); })/>
                        <div class="grow">{title.clone()}</div>
                    </div>
                }).collect_view()}
            }
        })}

        <h2>"How much help?"</h2>
        <SupportPicker/>
    }
}

#[component]
pub fn SupportPicker() -> impl IntoView {
    let app = expect_context::<App>();
    view! {
        <div class="levels">
            {LEVELS.into_iter().map(|(level, name, hint)| view! {
                <button class:active=move || app.data.with(|d| d.support == level)
                    aria-pressed=move || app.data.with(|d| d.support == level).to_string()
                    on:click=move |_| app.data.update(|d| d.support = level)>
                    <strong>{name}</strong><small>{hint}</small>
                </button>
            }).collect_view()}
        </div>
    }
}

const STARTERS: [(&str, &str); 3] = [
    (
        "Morning",
        "Drink some water\nWash face and brush teeth\nGet dressed\nLook at today's one thing",
    ),
    (
        "Evening",
        "Put phone on charge\nBrush teeth\nSet out tomorrow's clothes\nLights off",
    ),
    (
        "10-minute clean",
        "Bin the rubbish\nDishes to the kitchen\nClear one surface",
    ),
];

#[component]
pub fn Routines() -> impl IntoView {
    let app = expect_context::<App>();
    let name = RwSignal::new(String::new());
    let steps = RwSignal::new(String::new());
    let save = move |_| {
        let lines = braindump::split(&steps.get_untracked());
        let title = name.get_untracked().trim().to_string();
        if title.is_empty() || lines.is_empty() {
            app.say("A routine needs a name and at least one step.");
            return;
        }
        app.data.update(|d| {
            let id = d.new_id();
            d.routines.push(Routine {
                id,
                name: title,
                steps: lines.into_iter().map(|s| (s, 3)).collect(),
                runs: 0,
            });
        });
        name.set(String::new());
        steps.set(String::new());
    };
    view! {
        <h1>"Routines"</h1>
        {move || app.data.with(|d| d.routines.clone()).into_iter().map(|r| {
            let id = r.id;
            let spec = FocusSpec { steps: r.steps.clone(), routine: Some(id), task: None };
            view! {
                <div class="item">
                    <div class="grow"><strong>{r.name}</strong><small>{format!("{} steps \u{b7} done {} times", r.steps.len(), r.runs)}</small></div>
                    <button class="primary" on:click=move |_| app.show(Screen::Focus(spec.clone()))>"Start"</button>
                    <button aria-label="Delete routine" on:click=move |_| {
                        if platform::ask("Delete this routine?") {
                            app.data.update(|d| d.routines.retain(|r| r.id != id));
                        }
                    }>"\u{d7}"</button>
                </div>
            }
        }).collect_view()}
        <section class="card">
            <h2>"New routine"</h2>
            <div class="row">
                {STARTERS.into_iter().map(|(n, s)| view! {
                    <button on:click=move |_| { name.set(n.into()); steps.set(s.into()); }>{n}</button>
                }).collect_view()}
            </div>
            <label for="rname">"Name"</label>
            <input id="rname" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev))/>
            <label for="rsteps">"Steps, one per line"</label>
            <textarea id="rsteps" rows="4" prop:value=move || steps.get() on:input=move |ev| steps.set(event_target_value(&ev))></textarea>
            <button class="primary" on:click=save>"Save routine"</button>
        </section>
    }
}

#[component]
pub fn More() -> impl IntoView {
    let app = expect_context::<App>();
    let week = today().0 - 6;
    let stats = move || {
        app.data.with(|d| {
            let done: Vec<_> = d
                .tasks
                .iter()
                .filter_map(|t| t.completed.map(|c| (c, t.title.clone())))
                .collect();
            let recent = done.iter().filter(|(c, _)| c.0 >= week).count();
            let runs: u32 = d.routines.iter().map(|r| r.runs).sum();
            (done, recent, runs)
        })
    };
    let ai = match NoModel.capability() {
        Capability::Unavailable { reason } => reason,
        Capability::Ready { model } => model,
    };
    view! {
        <h1>"Progress"</h1>
        {move || {
            let (mut done, recent, runs) = stats();
            done.sort_by_key(|x| std::cmp::Reverse(x.0));
            view! {
                <div class="stats">
                    <div><b>{recent}</b><small>"tasks, last 7 days"</small></div>
                    <div><b>{done.len()}</b><small>"tasks in total"</small></div>
                    <div><b>{runs}</b><small>"routines finished"</small></div>
                </div>
                {done.into_iter().take(10).map(|(c, t)| view! {
                    <div class="item"><div class="grow">{t}<small>{c.iso()}</small></div></div>
                }).collect_view()}
            }
        }}
        <h2>"Your data"</h2>
        <section class="card">
            <p class="muted">"Everything stays on this device. Room photos are not part of the backup file."</p>
            <button on:click=move |_| platform::download("unstuck-backup.json", &app.data.with_untracked(store::export), "application/json")>"Export backup"</button>
            <label for="import">"Import a backup (replaces your tasks and routines)"</label>
            <input id="import" type="file" accept="application/json" on:change=move |ev| {
                spawn_local(async move {
                    let Ok(value) = platform::read_text(ev.into()).await else { return };
                    let Some(text) = value.as_string() else { return };
                    match store::import(&text) {
                        Ok(data) => {
                            if platform::ask("Replace your current tasks and routines with this backup?") {
                                app.data.set(data);
                                app.say("Backup imported.");
                            }
                        }
                        Err(e) => app.say(format!("Not imported: {e}")),
                    }
                });
            }/>
            <button class="danger" on:click=move |_| {
                if platform::ask("Delete all tasks and routines on this device?") {
                    app.data.set(AppData::default());
                }
            }>"Delete tasks and routines"</button>
        </section>
        <h2>"About the planner"</h2>
        <p class="muted">"Breakdowns come from built-in, hand-written plans, not AI. "{ai}</p>
    }
}
