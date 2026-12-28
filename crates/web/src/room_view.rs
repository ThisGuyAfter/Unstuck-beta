//! Room Reset: one kind of thing at a time. A local vision model can add hints
//! from a photo, but the reset never depends on it.

use crate::{platform, today, App};
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::BTreeMap;
use unstuck_core::json::{self, Value};
use unstuck_core::room::PASSES;
use unstuck_core::vision::{self, Finding};
use wasm_bindgen::closure::Closure;

#[derive(Clone, Default, PartialEq)]
struct Session {
    date: String,
    before: String,
    after: String,
    actions: Vec<(String, bool)>,
}

fn encode(list: &[Session]) -> String {
    let s = |v: &str| Value::Str(v.to_string());
    Value::Arr(
        list.iter()
            .map(|x| {
                let actions = x
                    .actions
                    .iter()
                    .map(|(t, d)| Value::Arr(vec![s(t), Value::Bool(*d)]))
                    .collect();
                Value::Obj(BTreeMap::from([
                    ("date".to_string(), s(&x.date)),
                    ("before".to_string(), s(&x.before)),
                    ("after".to_string(), s(&x.after)),
                    ("actions".to_string(), Value::Arr(actions)),
                ]))
            })
            .collect(),
    )
    .write()
}

fn decode(text: &str) -> Option<Vec<Session>> {
    let value = json::parse(text).ok()?;
    let text_of = |v: &Value, k: &str| v.get(k).and_then(Value::str).unwrap_or("").to_string();
    // Only our own JPEG data is ever shown as a picture.
    let photo = |v: &Value, k: &str| {
        Some(text_of(v, k))
            .filter(|p| p.starts_with("data:image/"))
            .unwrap_or_default()
    };
    Some(
        value
            .arr()
            .iter()
            .map(|x| Session {
                date: text_of(x, "date"),
                before: photo(x, "before"),
                after: photo(x, "after"),
                actions: x
                    .get("actions")
                    .map_or(&[][..], Value::arr)
                    .iter()
                    .filter_map(|a| {
                        Some((
                            a.arr().first()?.str()?.to_string(),
                            a.arr().get(1) == Some(&Value::Bool(true)),
                        ))
                    })
                    .collect(),
            })
            .collect(),
    )
}

#[component]
fn Photo(label: &'static str, id: &'static str, photo: RwSignal<String>) -> impl IntoView {
    let app = expect_context::<App>();
    view! {
        <div class="photo">
            <label for=id>{label}</label>
            <input id=id type="file" accept="image/*" on:change=move |ev| {
                spawn_local(async move {
                    match platform::read_image(ev.into()).await {
                        Ok(v) => { if let Some(url) = v.as_string() { photo.set(url); } }
                        Err(_) => app.say("That photo could not be read."),
                    }
                });
            }/>
            {move || (!photo.get().is_empty()).then(|| view! { <img src=photo.get() alt=label/> })}
        </div>
    }
}

/// The session in progress. It lives in `App`, so changing tabs keeps it.
#[derive(Clone, Copy, Default)]
pub struct Draft {
    before: RwSignal<String>,
    after: RwSignal<String>,
    /// Which pass is showing, once the reset has started.
    step: RwSignal<Option<usize>>,
    done: RwSignal<Vec<(String, bool)>>,
    found: RwSignal<Vec<Finding>>,
    status: RwSignal<String>,
    busy: RwSignal<bool>,
}

#[component]
fn Photo(label: &'static str, id: &'static str, photo: RwSignal<String>) -> impl IntoView {
    let app = expect_context::<App>();
    view! {
        <div class="photo">
            <label for=id>{label}</label>
            <input id=id type="file" accept="image/*" on:change=move |ev| {
                spawn_local(async move {
                    match platform::read_image(ev.into()).await {
                        Ok(v) => { if let Some(url) = v.as_string() { photo.set(url); } }
                        Err(_) => app.say("That photo could not be read."),
                    }
                });
            }/>
            {move || (!photo.get().is_empty()).then(|| view! { <img src=photo.get() alt=label/> })}
        </div>
    }
}

/// The session in progress. It lives in `App`, so changing tabs keeps it.
#[derive(Clone, Copy, Default)]
pub struct Draft {
    before: RwSignal<String>,
    after: RwSignal<String>,
    seen: RwSignal<Vec<Seen>>,
    actions: RwSignal<Vec<(String, bool)>>,
    show_all: RwSignal<bool>,
    found: RwSignal<Vec<Finding>>,
    status: RwSignal<String>,
    busy: RwSignal<bool>,
}

#[component]
pub fn Room() -> impl IntoView {
    let app = expect_context::<App>();
    let Draft {
        before,
        after,
        step,
        done,
        found,
        status,
        busy,
    } = app.room;
    let history = RwSignal::new(None::<Vec<Session>>);

    spawn_local(async move {
        match platform::idb_get("rooms").await {
            Ok(v) => history.set(match v.as_string() {
                Some(t) => decode(&t),
                None => Some(Vec::new()),
            }),
            Err(_) => app.say("Saved room sessions could not be opened."),
        }
    });
    let persist = move || {
        if let Some(list) = history.get_untracked() {
            let text = encode(&list);
            spawn_local(async move {
                if platform::idb_set("rooms", &text).await.is_err() {
                    app.say("Could not save. Storage may be full.");
                }
            });
        }
    };

    // Analysis starts by itself, so there is no extra button or decision.
    let analysed = StoredValue::new(before.get_untracked());
    Effect::new(move |_| {
        let photo = before.get();
        if photo == analysed.get_value() {
            return;
        }
        analysed.set_value(photo.clone());
        found.set(Vec::new());
        status.set(String::new());
        if photo.is_empty() {
            return;
        }
        busy.set(true);
        status.set("Looking at your photo. You can start without waiting.".to_string());
        spawn_local(async move {
            let progress = Closure::<dyn FnMut(String)>::new(move |text: String| status.set(text));
            let result =
                platform::analyze_photo(&photo, &vision::labels().join("|"), &progress).await;
            // Ignore the answer if the photo changed while the model was working.
            if before.get_untracked() != photo {
                return;
            }
            busy.set(false);
            match result
                .ok()
                .and_then(|v| v.as_string())
                .and_then(|t| vision::parse(&t).ok())
            {
                Some(detections) => {
                    found.set(vision::findings(&detections));
                    status.set(
                        "Photo checked. Hints appear on the steps they belong to.".to_string(),
                    );
                }
                None => status
                    .set("The photo could not be checked. The reset works without it.".to_string()),
            }
        });
    });

    let record = move |i: usize, did: Option<bool>| {
        if let Some(did) = did {
            done.update(|d| d.push((PASSES[i].1.to_string(), did)));
        }
        step.set(Some(i + 1));
        platform::to_top();
    };
    let clear = move || {
        before.set(String::new());
        after.set(String::new());
        step.set(None);
        done.set(Vec::new());
    };
    let save = move |_| {
        if history.with_untracked(Option::is_none) {
            app.say("Saved sessions are not available, so nothing was saved.");
            return;
        }
        history.update(|h| {
            if let Some(h) = h {
                h.insert(
                    0,
                    Session {
                        date: today().iso(),
                        before: before.get_untracked(),
                        after: after.get_untracked(),
                        actions: done.get_untracked(),
                    },
                );
                h.truncate(12);
            }
        });
        persist();
        clear();
        app.say("Session saved.");
    };

    view! {
        <h1>"Room reset"</h1>
        {move || match step.get() {
            None => view! {
                <p>"One kind of thing at a time. Stop whenever you like."</p>
                <button class="primary wide" on:click=move |_| { done.set(Vec::new()); step.set(Some(0)); }>"Start the reset"</button>
                <Photo label="Add a photo (optional)" id="before" photo=before/>
                <small>"Checked on this device, never uploaded. The first photo downloads about 160 MB."</small>
                <p role="status">{move || status.get()}</p>
            }.into_any(),
            Some(i) if i < PASSES.len() => {
                let (kind, name, text) = PASSES[i];
                view! {
                    <div class="focus">
                        <p class="muted">{format!("{} of {}", i + 1, PASSES.len())}</p>
                        <h2>{name}</h2>
                        <p class="big">{text}</p>
                        {move || found.get().iter().find(|f| f.kind == kind).map(|f| view! {
                            <p class="hint">{format!("In your photo, maybe: {}.", f.hint())}</p>
                        })}
                        <div class="row">
                            <button class="primary" on:click=move |_| record(i, Some(true))>"Done"</button>
                            <button on:click=move |_| record(i, None)>"None here"</button>
                            <button on:click=move |_| record(i, Some(false))>"Skip"</button>
                        </div>
                        <button on:click=move |_| step.set(Some(PASSES.len()))>"Stop here"</button>
                        <p role="status" class="muted">{move || busy.get().then(|| status.get())}</p>
                    </div>
                }.into_any()
            }
            Some(_) => view! {
                <section class="card accent">
                    <p class="big">{move || format!(
                        "{} done. The room is better than it was.",
                        done.with(|d| d.iter().filter(|x| x.1).count())
                    )}</p>
                    <Photo label="After photo (optional)" id="after" photo=after/>
                    <div class="row">
                        <button class="primary" on:click=save>"Save"</button>
                        <button on:click=move |_| clear()>"Close without saving"</button>
                    </div>
                </section>
            }.into_any(),
        }}
        {move || (!before.get().is_empty() && !after.get().is_empty()).then(|| view! {
            <div class="compare">
                <img src=before.get() alt="Before"/><img src=after.get() alt="After"/>
            </div>
        })}
        <h2>"Past sessions"</h2>
        {move || history.get().unwrap_or_default().into_iter().enumerate().map(|(i, s)| {
            let done = s.actions.iter().filter(|a| a.1).count();
            view! {
                <section class="card">
                    <strong>{s.date}</strong>
                    <small>{format!("{done} of {} actions done", s.actions.len())}</small>
                    <div class="compare">
                        {(!s.before.is_empty()).then(|| view! { <img src=s.before alt="Before"/> })}
                        {(!s.after.is_empty()).then(|| view! { <img src=s.after alt="After"/> })}
                    </div>
                    <button class="danger" on:click=move |_| {
                        if platform::ask("Delete this session and its photos?") {
                            history.update(|h| { if let Some(h) = h { h.remove(i); } });
                            persist();
                        }
                    }>"Delete"</button>
                </section>
            }
        }).collect_view()}
    }
}
