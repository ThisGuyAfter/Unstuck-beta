//! Room Reset. A local vision model looks for objects; the person corrects it.

use crate::{platform, today, App};
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::BTreeMap;
use unstuck_core::json::{self, Value};
use unstuck_core::model::SupportLevel;
use unstuck_core::room::{self, Seen};
use unstuck_core::vision::{self, Finding};
use wasm_bindgen::closure::Closure;

const CHOICES: [(Seen, &str); 7] = [
    (Seen::Rubbish, "Rubbish"),
    (Seen::Dishes, "Cups or dishes"),
    (Seen::Clothes, "Loose clothes"),
    (Seen::Papers, "Loose papers"),
    (Seen::OutOfPlace, "Things from other rooms"),
    (Seen::Bedding, "Messy bedding or blankets"),
    (Seen::Surface, "A cluttered surface"),
];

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
        seen,
        actions,
        show_all,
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

    // A new or changed photo makes earlier findings meaningless.
    let analysed = StoredValue::new(before.get_untracked());
    Effect::new(move |_| {
        let photo = before.get();
        if photo != analysed.get_value() {
            analysed.set_value(photo);
            found.set(Vec::new());
            actions.set(Vec::new());
            status.set(String::new());
        }
    });
    let analyse = move |_| {
        let photo = before.get_untracked();
        if photo.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        status.set("Starting\u{2026}".to_string());
        spawn_local(async move {
            let progress = Closure::<dyn FnMut(String)>::new(move |text: String| status.set(text));
            let result =
                platform::analyze_photo(&photo, &vision::labels().join("|"), &progress).await;
            busy.set(false);
            // Ignore the answer if the photo changed while the model was working.
            if before.get_untracked() != photo {
                return;
            }
            match result.ok().and_then(|v| v.as_string()).and_then(|t| vision::parse(&t).ok()) {
                Some(detections) => {
                    let list = vision::findings(&detections);
                    status.set(if list.is_empty() {
                        "I could not pick anything out. Try a brighter photo, or tick things below.".to_string()
                    } else {
                        "Here is what it looks like. It can be wrong, so remove anything that is not there.".to_string()
                    });
                    found.set(list);
                }
                None => status.set(
                    "The model could not run. The first use needs internet. You can still tick things below.".to_string(),
                ),
            }
        });
    };

    let build = move |_| {
        let spotted = found.get_untracked();
        // Ticks cover what the model missed; kinds it found already have an action.
        let ticked: Vec<Seen> = seen
            .get_untracked()
            .into_iter()
            .filter(|s| spotted.iter().all(|f| f.kind != *s))
            .collect();
        let mut list: Vec<(String, bool)> = spotted.iter().map(|f| (f.action(), false)).collect();
        list.extend(
            room::plan(&ticked, SupportLevel::Some)
                .0
                .iter()
                .map(|a| (a.text.to_string(), false)),
        );
        if list.is_empty() {
            app.say("Nothing to plan yet. Analyse a photo or tick what you see.");
        }
        actions.set(list);
        show_all.set(app.data.with_untracked(|d| d.support != SupportLevel::Lots));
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
                        actions: actions.get_untracked(),
                    },
                );
                h.truncate(12);
            }
        });
        persist();
        before.set(String::new());
        after.set(String::new());
        actions.set(Vec::new());
        seen.set(Vec::new());
        found.set(Vec::new());
        status.set(String::new());
        app.say("Session saved.");
    };

    view! {
        <h1>"Room reset"</h1>
        <p class="muted">"Your photo is analysed on this device and is never uploaded."</p>
        <Photo label="Before photo (optional)" id="before" photo=before/>
        {move || (!before.get().is_empty()).then(|| view! {
            <button class="primary" disabled=move || busy.get() on:click=analyse>
                {move || if busy.get() { "Working\u{2026}" } else { "Find things in this photo" }}
            </button>
            <small>"First use downloads about 160 MB from Hugging Face and jsDelivr. Use Wi-Fi."</small>
        })}
        <p role="status">{move || status.get()}</p>
        {move || (!found.get().is_empty()).then(|| view! {
            <div class="marked">
                <img src=before.get() alt="Your photo with the found items outlined"/>
                {found.get().iter().enumerate().flat_map(|(n, f)| f.items.iter().map(move |d| view! {
                    <span style=format!(
                        "left:{}%;top:{}%;width:{}%;height:{}%",
                        d.x0 * 100.0, d.y0 * 100.0, (d.x1 - d.x0) * 100.0, (d.y1 - d.y0) * 100.0
                    )><b>{n + 1}</b></span>
                }).collect::<Vec<_>>()).collect_view()}
            </div>
            {found.get().into_iter().enumerate().map(|(n, f)| view! {
                <div class="item">
                    <b>{n + 1}</b>
                    <div class="grow">{f.action()}</div>
                    <button aria-label="Not there" on:click=move |_| {
                        found.update(|list| { list.remove(n); });
                        actions.set(Vec::new());
                    }>"\u{d7}"</button>
                </div>
            }).collect_view()}
        })}
        <fieldset>
            <legend>"Anything else you can see?"</legend>
            {CHOICES.into_iter().map(|(kind, name)| view! {
                <label class="check">
                    <input type="checkbox" prop:checked=move || seen.with(|s| s.contains(&kind))
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            seen.update(|s| { s.retain(|x| *x != kind); if on { s.push(kind); } });
                        }/>
                    {name}
                </label>
            }).collect_view()}
        </fieldset>
        <button class="primary" on:click=build>"Make my plan"</button>
        {move || {
            let list = actions.get();
            if list.is_empty() {
                return ().into_any();
            }
            // With lots of help, show finished actions and the next one only.
            let limit = if show_all.get() { list.len() } else {
                list.iter().position(|a| !a.1).map_or(list.len(), |i| i + 1)
            };
            let hidden = list.len() - limit;
            view! {
                <section class="card">
                    {list.into_iter().take(limit).enumerate().map(|(i, (text, done))| view! {
                        <label class="check">
                            <input type="checkbox" prop:checked=done
                                on:change=move |ev| actions.update(|a| a[i].1 = event_target_checked(&ev))/>
                            {text}
                        </label>
                    }).collect_view()}
                    {(hidden > 0).then(|| view! { <button on:click=move |_| show_all.set(true)>"Show the whole list"</button> })}
                </section>
                <Photo label="After photo (optional)" id="after" photo=after/>
                <button class="primary" on:click=save>"Save this session"</button>
            }.into_any()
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
