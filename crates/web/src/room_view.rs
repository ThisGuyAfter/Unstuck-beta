//! Room Reset: a photo, then the whole plan, then one job at a time. Local
//! vision models add hints; the plan never depends on them.

use crate::{platform, today, App};
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::BTreeMap;
use unstuck_core::json::{self, Value};
use unstuck_core::room::{self, Job, Seen};
use unstuck_core::vision;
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

/// The session in progress. It lives in `App`, so changing tabs keeps it.
#[derive(Clone, Copy, Default)]
pub struct Draft {
    before: RwSignal<String>,
    after: RwSignal<String>,
    no_photo: RwSignal<bool>,
    hints: RwSignal<Vec<(Seen, String)>>,
    more: RwSignal<Vec<(Seen, String)>>,
    removed: RwSignal<Vec<String>>,
    added: RwSignal<Vec<String>>,
    running: RwSignal<Vec<Job>>,
    step: RwSignal<Option<usize>>,
    done: RwSignal<Vec<(String, bool)>>,
    status: RwSignal<String>,
    busy: RwSignal<bool>,
}

impl Draft {
    fn plan(self) -> Vec<Job> {
        let mut hints = self.hints.get();
        hints.extend(self.more.get());
        let removed = self.removed.get();
        let mut jobs = room::jobs(&hints);
        jobs.extend(self.added.get().into_iter().map(|text| Job {
            title: "Your job".to_string(),
            text,
            hint: String::new(),
        }));
        jobs.retain(|j| !removed.contains(&j.text));
        jobs
    }

    /// Runs a model on the current photo. `deep` is the bigger one.
    fn look(self, app: App, deep: bool) {
        let photo = self.before.get_untracked();
        if photo.is_empty() || self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.status.set("Starting\u{2026}".to_string());
        if deep {
            platform::set_flag(true);
        }
        let labels = if deep {
            String::new()
        } else {
            vision::labels().join("|")
        };
        spawn_local(async move {
            let status = self.status;
            let progress = Closure::<dyn FnMut(String)>::new(move |text: String| status.set(text));
            let result = platform::analyze_photo(&photo, &labels, &progress).await;
            if deep {
                platform::set_flag(false);
            }
            self.busy.set(false);
            // The photo changed while the model was working.
            if self.before.get_untracked() != photo {
                // Check the new one instead.
                self.status.set(String::new());
                self.look(app, false);
                return;
            }
            let answer = result.ok().and_then(|v| v.as_string());
            let hints = if deep {
                answer.map(|a| vision::answer_hints(&a))
            } else {
                answer.and_then(|t| vision::parse(&t).ok()).map(|d| {
                    vision::findings(&d)
                        .iter()
                        .map(|f| (f.kind, f.hint()))
                        .collect()
                })
            };
            match hints {
                Some(hints) => {
                    self.status.set(if hints.is_empty() {
                        "Photo checked. I could not pick out anything specific.".to_string()
                    } else {
                        "Photo checked. What I noticed is marked below. It can be wrong."
                            .to_string()
                    });
                    if deep {
                        self.more.set(hints)
                    } else {
                        self.hints.set(hints)
                    }
                }
                None => {
                    self.status.set(
                        "The photo could not be checked. The plan works without it.".to_string(),
                    );
                    app.say("Photo check did not finish.");
                }
            }
        });
    }
}

#[component]
fn Photo(label: &'static str, id: &'static str, photo: RwSignal<String>) -> impl IntoView {
    let app = expect_context::<App>();
    view! {
        <div class="photo">
            <label for=id class="filebutton">{label}</label>
            <input class="hidden" id=id type="file" accept="image/*" on:change=move |ev| {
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

#[component]
pub fn Room() -> impl IntoView {
    let app = expect_context::<App>();
    let draft = app.room;
    let Draft {
        before,
        after,
        no_photo,
        hints,
        more,
        removed,
        added,
        running,
        step,
        done,
        status,
        busy,
    } = draft;
    let history = RwSignal::new(None::<Vec<Session>>);
    // A flag left behind with nothing running means the page died mid-check.
    let crashed = platform::flagged() && !busy.get_untracked();
    if crashed {
        platform::set_flag(false);
    }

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

    let analysed = StoredValue::new(before.get_untracked());
    Effect::new(move |_| {
        let photo = before.get();
        if photo == analysed.get_value() {
            return;
        }
        analysed.set_value(photo.clone());
        hints.set(Vec::new());
        more.set(Vec::new());
        removed.set(Vec::new());
        status.set(String::new());
        if !photo.is_empty() {
            draft.look(app, false);
        }
    });

    let clear = move || {
        before.set(String::new());
        after.set(String::new());
        no_photo.set(false);
        removed.set(Vec::new());
        added.set(Vec::new());
        step.set(None);
        done.set(Vec::new());
    };
    let record = move |i: usize, did: bool| {
        let title = running.with_untracked(|r| r.get(i).map(|j| j.title.clone()));
        done.update(|d| d.push((title.unwrap_or_default(), did)));
        step.set(Some(i + 1));
        platform::to_top();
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
    let new_job = RwSignal::new(String::new());
    let planning = move || no_photo.get() || !before.get().is_empty();

    view! {
        <h1>"Room reset"</h1>
        {move || match step.get() {
            None => view! {
                <Photo label="Take or choose a photo" id="before" photo=before/>
                {move || (!planning()).then(|| view! {
                    <button class="wide" on:click=move |_| no_photo.set(true)>"Plan without a photo"</button>
                    <small>"Photos are checked on this device and never uploaded. The first one downloads about 160 MB."</small>
                })}
                <p role="status">{move || status.get()}</p>
                {move || planning().then(|| view! {
                    <h2>"Your plan"</h2>
                    <ol class="plan">
                        {move || draft.plan().into_iter().map(|job| {
                            let text = job.text.clone();
                            view! {
                                <li class="item">
                                    <div class="grow">
                                        <strong>{job.title}</strong>
                                        <small>{job.text}</small>
                                        {(!job.hint.is_empty()).then(|| view! { <span class="hint">{format!("Noticed: {}", job.hint)}</span> })}
                                    </div>
                                    <button aria-label="Remove this job" on:click=move |_| removed.update(|r| r.push(text.clone()))>"\u{d7}"</button>
                                </li>
                            }
                        }).collect_view()}
                    </ol>
                    <div class="row">
                        <input class="grow" aria-label="Add your own job" placeholder="Add something you can see"
                            prop:value=move || new_job.get() on:input=move |ev| new_job.set(event_target_value(&ev))/>
                        <button on:click=move |_| {
                            let text = new_job.get_untracked().trim().to_string();
                            if !text.is_empty() {
                                added.update(|a| a.push(text));
                                new_job.set(String::new());
                            }
                        }>"Add"</button>
                    </div>
                    <button class="primary wide" on:click=move |_| {
                        let jobs = untrack(|| draft.plan());
                        if !jobs.is_empty() {
                            running.set(jobs);
                            done.set(Vec::new());
                            step.set(Some(0));
                            platform::to_top();
                        }
                    }>"Start, one at a time"</button>
                    {move || (!before.get().is_empty()).then(|| view! {
                        <button class="wide" disabled=move || busy.get() on:click=move |_| draft.look(app, true)>"Look harder (experimental)"</button>
                        <small>"A bigger model: about 390 MB more, slow, and it may not run on a phone."</small>
                        {crashed.then(|| view! { <small>"Last time it did not finish, so it may be too much for this device."</small> })}
                    })}
                    <button class="wide" on:click=move |_| clear()>"Start over"</button>
                })}
            }.into_any(),
            Some(i) if i < running.with(Vec::len) => {
                let total = running.with(Vec::len);
                let job = running.with(|r| r[i].clone());
                view! {
                    <div class="focus">
                        <p class="muted">{format!("{} of {total}", i + 1)}</p>
                        <h2>{job.title}</h2>
                        <p class="big">{job.text}</p>
                        {(!job.hint.is_empty()).then(|| view! { <p class="hint">{format!("Noticed: {}", job.hint)}</p> })}
                        <div class="row">
                            <button class="primary" on:click=move |_| record(i, true)>"Done"</button>
                            <button on:click=move |_| record(i, false)>"Skip"</button>
                        </div>
                        <button on:click=move |_| step.set(Some(total))>"Stop here"</button>
                    </div>
                }.into_any()
            }
            Some(_) => view! {
                <section class="card accent">
                    <p class="big">{move || match done.with(|d| d.iter().filter(|x| x.1).count()) {
                        0 => "Stopping is fine.".to_string(),
                        n => format!("{n} done. The room is better than it was."),
                    }}</p>
                    <Photo label="Take an after photo" id="after" photo=after/>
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
