use crate::{platform, today, App, FocusSpec, Screen};
use leptos::prelude::*;
use leptos::task::spawn_local;
use unstuck_core::model::SupportLevel;
use unstuck_core::planner::{self, Outcome};
use unstuck_core::{braindump, stuck};

#[derive(Clone, Copy, PartialEq)]
pub enum Barrier {
    Start,
    Choose,
    Avoid,
    Time,
    Forget,
    Overwhelm,
    Switch,
}

pub const BARRIERS: [(Barrier, &str); 7] = [
    (Barrier::Start, "I can't get started"),
    (Barrier::Choose, "I can't pick what to do"),
    (Barrier::Overwhelm, "I'm overwhelmed"),
    (Barrier::Avoid, "I keep avoiding it"),
    (Barrier::Time, "I'm going to be late"),
    (Barrier::Forget, "I'll forget something"),
    (Barrier::Switch, "I can't stop and switch"),
];

fn focus(app: App, steps: Vec<(String, u32)>, task: Option<u64>) {
    app.show(Screen::Focus(FocusSpec {
        steps,
        routine: None,
        task,
    }));
}

/// Start a two-minute timer on only the first tiny action.
fn tiny_start(app: App, text: &str, task: Option<u64>) {
    match planner::plan(text, SupportLevel::Lots) {
        Outcome::Planned(plan) => {
            let first = plan.steps[0].text.clone();
            focus(app, vec![(first, 2)], task);
        }
        Outcome::NeedsDetail { .. } => app.say("Write the task first."),
    }
}

/// The n-th open task, shortest first, wrapping round.
fn pick(app: App, n: usize) -> Option<(u64, String)> {
    app.data.with(|d| {
        let mut open: Vec<_> = d
            .tasks
            .iter()
            .filter(|t| t.completed.is_none() && !d.is_blocked(t))
            .collect();
        open.sort_by_key(|t| (t.minutes.unwrap_or(15), t.id));
        (!open.is_empty())
            .then(|| open[n % open.len()])
            .map(|t| (t.id, t.title.clone()))
    })
}

#[component]
pub fn StuckScreen(barrier: Barrier) -> impl IntoView {
    let app = expect_context::<App>();
    let title = BARRIERS.iter().find(|b| b.0 == barrier).map_or("", |b| b.1);
    let body = match barrier {
        Barrier::Start => view! { <Start/> }.into_any(),
        Barrier::Choose => view! { <Choose/> }.into_any(),
        Barrier::Avoid => view! { <Avoid/> }.into_any(),
        Barrier::Time => view! { <Late/> }.into_any(),
        Barrier::Forget => view! { <Forget/> }.into_any(),
        Barrier::Overwhelm => view! { <Overwhelm/> }.into_any(),
        Barrier::Switch => view! { <Switch/> }.into_any(),
    };
    view! {
        <button on:click=move |_| app.show(Screen::None)>"\u{2190} Back"</button>
        <h1>{title}</h1>
        {body}
    }
}

#[component]
fn Start() -> impl IntoView {
    let app = expect_context::<App>();
    let suggested = app
        .data
        .with_untracked(|d| d.suggest(today()).map(|t| t.title.clone()));
    let text = RwSignal::new(suggested.unwrap_or_default());
    view! {
        <p>"You only have to do the first two minutes."</p>
        <label for="start">"What is it?"</label>
        <input id="start" prop:value=move || text.get() on:input=move |ev| text.set(event_target_value(&ev))/>
        <div class="row">
            <button class="primary" on:click=move |_| {
                // A tiny start never marks the whole task done.
                tiny_start(app, &text.get_untracked(), None);
            }>"Give me 2 minutes"</button>
        </div>
    }
}

#[component]
fn Choose() -> impl IntoView {
    let app = expect_context::<App>();
    let n = RwSignal::new(0usize);
    view! {
        <p>"I picked one. You don't have to compare them."</p>
        {move || match pick(app, n.get()) {
            None => view! { <p class="muted">"You have no open tasks. Add some on Home first."</p> }.into_any(),
            Some((id, title)) => {
                let start = title.clone();
                view! {
                    <section class="card accent">
                        <p class="big">{title}</p>
                        <div class="row">
                            <button class="primary" on:click=move |_| app.break_down(&start, Some(id))>"This one"</button>
                            <button on:click=move |_| n.update(|x| *x += 1)>"Not that one"</button>
                        </div>
                    </section>
                }.into_any()
            }
        }}
    }
}

#[component]
fn Avoid() -> impl IntoView {
    let app = expect_context::<App>();
    let why = RwSignal::new(None::<usize>);
    let text = RwSignal::new(String::new());
    view! {
        <p>"What makes it hard?"</p>
        <div class="levels">
            {stuck::AVOIDING.iter().enumerate().map(|(i, (name, _))| view! {
                <button class:active=move || why.get() == Some(i) on:click=move |_| why.set(Some(i))>{*name}</button>
            }).collect_view()}
        </div>
        {move || why.get().map(|i| view! {
            <section class="card accent">
                <p class="big">{stuck::AVOIDING[i].1}</p>
                <label for="avoid">"The thing"</label>
                <input id="avoid" prop:value=move || text.get() on:input=move |ev| text.set(event_target_value(&ev))/>
                <div class="row">
                    <button class="primary" on:click=move |_| {
                        let t = text.get_untracked();
                        let label = if t.trim().is_empty() { "Just begin".to_string() } else { t };
                        focus(app, vec![(label, 5)], None);
                    }>"Try 5 minutes"</button>
                    <button on:click=move |_| app.break_down(&text.get_untracked(), None)>"Break it down"</button>
                </div>
            </section>
        })}
    }
}

#[component]
fn Late() -> impl IntoView {
    let app = expect_context::<App>();
    let arrive = RwSignal::new(String::new());
    let travel = RwSignal::new("20".to_string());
    let ready = RwSignal::new("30".to_string());
    let plan = move || {
        stuck::parse_clock(&arrive.get()).map(|at| {
            let n = |s: RwSignal<String>| s.get().parse().unwrap_or(0);
            stuck::leave_by(at, n(travel), n(ready))
        })
    };
    let field = |label: &'static str, kind: &'static str, value: RwSignal<String>| {
        view! {
            <label>{label}
                <input type=kind prop:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev))/>
            </label>
        }
    };
    view! {
        {field("I need to be there at", "time", arrive)}
        {field("Minutes to get there", "number", travel)}
        {field("Minutes to get ready", "number", ready)}
        {move || plan().map(|p| view! {
            <section class="card accent">
                <p class="big">"Start getting ready at "<b>{stuck::clock(p.get_ready)}</b></p>
                <p class="big">"Walk out the door at "<b>{stuck::clock(p.leave)}</b></p>
                <small>{format!("Includes {} spare minutes.", stuck::BUFFER)}</small>
                <div class="row">
                    <button class="primary" on:click=move |_| {
                        platform::download("leave-on-time.ics", &stuck::calendar(&today().iso(), p), "text/calendar");
                    }>"Add alerts to my calendar (today)"</button>
                </div>
            </section>
        })}
        <button on:click=move |_| app.show(Screen::Stuck(Barrier::Forget))>"Check what to take"</button>
    }
}

#[component]
fn Forget() -> impl IntoView {
    let app = expect_context::<App>();
    let items = RwSignal::new(None::<Vec<String>>);
    let packed = RwSignal::new(Vec::<String>::new());
    let new = RwSignal::new(String::new());
    spawn_local(async move {
        let saved = platform::idb_get("takelist")
            .await
            .ok()
            .and_then(|v| v.as_string());
        items.set(Some(braindump::split(
            saved
                .as_deref()
                .unwrap_or("Keys\nWallet\nPhone\nCharger\nMedication\nWater"),
        )));
    });
    let save = move || {
        if let Some(list) = items.get_untracked() {
            spawn_local(async move {
                if platform::idb_set("takelist", &list.join("\n"))
                    .await
                    .is_err()
                {
                    app.say("Could not save the list.");
                }
            });
        }
    };
    view! {
        <p>"Touch each thing as you tick it."</p>
        {move || items.get().unwrap_or_default().into_iter().map(|item| {
            let (a, b, c) = (item.clone(), item.clone(), item.clone());
            view! {
                <div class="item">
                    <label class="check grow">
                        <input type="checkbox" prop:checked=move || packed.with(|p| p.contains(&a))
                            on:change=move |_| packed.update(|p| {
                                if p.contains(&b) { p.retain(|x| *x != b) } else { p.push(b.clone()) }
                            })/>
                        {item.clone()}
                    </label>
                    <button aria-label=format!("Remove {item}") on:click=move |_| {
                        items.update(|l| { if let Some(l) = l { l.retain(|x| *x != c); } });
                        save();
                    }>"\u{d7}"</button>
                </div>
            }
        }).collect_view()}
        <div class="row">
            <input class="grow" aria-label="Add to the list" placeholder="Add something"
                prop:value=move || new.get() on:input=move |ev| new.set(event_target_value(&ev))/>
            <button on:click=move |_| {
                let text = new.get_untracked().trim().to_string();
                if !text.is_empty() {
                    items.update(|l| { if let Some(l) = l { l.push(text); } });
                    new.set(String::new());
                    save();
                }
            }>"Add"</button>
        </div>
    }
}

#[component]
fn Overwhelm() -> impl IntoView {
    let app = expect_context::<App>();
    view! {
        <p>"Nothing has to be solved right now. Check the basics first."</p>
        {["Had some water", "Had something to eat", "Been to the toilet", "Comfortable temperature", "Less noise or light if it's too much"]
            .into_iter().map(|x| view! { <label class="check"><input type="checkbox"/>{x}</label> }).collect_view()}
        <h2>"Then, only one thing"</h2>
        {move || match pick(app, 0) {
            None => view! { <p class="muted">"Nothing is waiting. Resting is fine."</p> }.into_any(),
            Some((_, title)) => {
                let start = title.clone();
                view! {
                    <section class="card accent">
                        <p class="big">{title}</p>
                        <button class="primary" on:click=move |_| tiny_start(app, &start, None)>"Just 2 minutes"</button>
                    </section>
                }.into_any()
            }
        }}
    }
}

#[component]
fn Switch() -> impl IntoView {
    let app = expect_context::<App>();
    let place = RwSignal::new(String::new());
    view! {
        <p>"Leave yourself a note so it is safe to stop."</p>
        <label for="place">"Where are you up to?"</label>
        <input id="place" placeholder="Next I was going to..."
            prop:value=move || place.get() on:input=move |ev| place.set(event_target_value(&ev))/>
        <div class="row">
            <button class="primary" on:click=move |_| {
                let note = place.get_untracked();
                if !note.trim().is_empty() {
                    app.data.update(|d| { let _ = d.add_task(&format!("Pick up: {}", note.trim())); });
                }
                focus(app, vec![
                    ("Finish only the sentence or action you are on. Save.".into(), 3),
                    ("Stand up and stretch. Look away from the screen.".into(), 1),
                    ("Go to the next thing and touch it.".into(), 1),
                ], None);
            }>"Wrap up in 5 minutes"</button>
        </div>
    }
}
