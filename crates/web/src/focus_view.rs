use crate::{platform, today, App, FocusSpec, Screen};
use leptos::prelude::*;
use std::time::Duration;
use unstuck_core::focus::Focus;

#[component]
pub fn FocusScreen(spec: FocusSpec) -> impl IntoView {
    let app = expect_context::<App>();
    let Some(session) = Focus::new(&spec.steps) else {
        return view! { <p>"No steps."</p> }.into_any();
    };
    let last = session.steps.len() - 1;
    let focus = RwSignal::new(session);
    let now = RwSignal::new(platform::now_ms() as u64);
    let ended = RwSignal::new(false);
    let clock = move || platform::now_ms() as u64;

    if let Ok(handle) =
        set_interval_with_handle(move || now.set(clock()), Duration::from_millis(500))
    {
        on_cleanup(move || handle.clear());
    }

    let advance = move |done: bool| {
        let at_end = focus.with_untracked(|f| f.index() == last);
        focus.update(|f| {
            if done {
                f.complete(clock())
            } else {
                f.skip(clock())
            }
        });
        if at_end {
            ended.set(true);
            if let Some(id) = spec.routine {
                if focus.with_untracked(|f| f.done_count()) > 0 {
                    app.data.update(|d| {
                        if let Some(r) = d.routines.iter_mut().find(|r| r.id == id) {
                            r.runs += 1;
                        }
                    });
                }
            }
        }
    };
    let advance = StoredValue::new(advance);
    let task = spec.task;

    view! {
        <button on:click=move |_| app.show(Screen::None)>"\u{2190} Stop for now"</button>
        {move || if ended.get() {
            view! {
                <div class="focus">
                    <h1>"That is the end of the list."</h1>
                    <p>{move || focus.with(|f| format!("{} of {} steps done. All of it counts.", f.done_count(), f.steps.len()))}</p>
                    {task.map(|id| view! {
                        <button class="primary" on:click=move |_| {
                            app.data.update(|d| { let _ = d.complete(id, today()); });
                            app.show(Screen::None);
                        }>"Mark the task complete"</button>
                    })}
                    <button on:click=move |_| app.show(Screen::None)>"Close"</button>
                </div>
            }.into_any()
        } else {
            view! {
                <div class="focus">
                    <p class="muted">{move || focus.with(|f| format!("Step {} of {}", f.index() + 1, f.steps.len()))}</p>
                    <h1>{move || focus.with(|f| f.current().text.clone())}</h1>
                    <div class="time">{move || {
                        let left = focus.with(|f| f.remaining_seconds(now.get()));
                        format!("{:02}:{:02}", left / 60, left % 60)
                    }}</div>
                    <p class="muted">{move || if focus.with(|f| f.remaining_seconds(now.get())) == 0 {
                        "Time is up. Carry on, add more, or stop."
                    } else {
                        "No rush."
                    }}</p>
                    <div class="row">
                        <button class="primary" on:click=move |_| {
                            let at = clock();
                            now.set(at);
                            focus.update(|f| if f.is_running() { f.pause(at) } else { f.start(at) });
                        }>{move || if focus.with(Focus::is_running) { "Pause" } else { "Start timer" }}</button>
                        <button on:click=move |_| focus.update(|f| f.add_time(120))>"+2 min"</button>
                    </div>
                    <div class="row">
                        <button on:click=move |_| focus.update(|f| f.previous(clock()))>"Previous"</button>
                        <button on:click=move |_| advance.with_value(|a| a(false))>"Skip"</button>
                        <button class="primary" on:click=move |_| advance.with_value(|a| a(true))>"Done"</button>
                    </div>
                </div>
            }.into_any()
        }}
    }
    .into_any()
}
