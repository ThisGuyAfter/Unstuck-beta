use crate::views::LEVELS;
use crate::{App, FocusSpec, Screen};
use leptos::prelude::*;
use unstuck_core::braindump;
use unstuck_core::planner::{self, Outcome, Plan};

#[component]
pub fn PlanScreen(plan: Plan, task: Option<u64>) -> impl IntoView {
    let app = expect_context::<App>();
    let original = plan.original.clone();
    let support = plan.support;
    // Details are folded into the step text so edits and saves keep them.
    let steps = RwSignal::new(
        plan.steps
            .iter()
            .map(|s| {
                let text = if s.details.is_empty() {
                    s.text.clone()
                } else {
                    format!("{}: {}", s.text, s.details.join(" "))
                };
                (text, s.minutes)
            })
            .collect::<Vec<_>>(),
    );
    let all = RwSignal::new(support != unstuck_core::model::SupportLevel::Lots);
    let again = original.clone();
    let parts = plan.kind == "your-parts";
    let general = plan.kind == "general";

    let save = {
        let original = original.clone();
        move |_| {
            app.data.update(|d| {
                for (text, minutes) in steps.get_untracked() {
                    if let Ok(id) = d.add_task(&text) {
                        if let Some(t) = d.task_mut(id) {
                            t.minutes = Some(minutes);
                            t.category = original.clone();
                        }
                    }
                }
            });
            app.show(Screen::None);
            app.say("Steps added to your tasks.");
        }
    };

    view! {
        <button on:click=move |_| app.show(Screen::None)>"\u{2190} Back"</button>
        <h1>{original.clone()}</h1>
        <p class="muted">{move || {
            let total: u32 = steps.with(|s| s.iter().map(|x| x.1).sum());
            format!("About {total} minutes. A guess, not a deadline.")
        }}</p>
        {(!parts).then(|| view! {
            <div class="row">
                {LEVELS.into_iter().map(|(level, name, _)| {
                    let text = again.clone();
                    view! {
                        <button class:active={level == support} on:click=move |_| {
                            app.data.update(|d| d.support = level);
                            if let Outcome::Planned(plan) = planner::plan(&text, level) {
                                app.show(Screen::Plan { plan, task });
                            }
                        }>{name}</button>
                    }
                }).collect_view()}
            </div>
        })}
        {general.then(|| {
            let task_name = original.clone();
            view! {
                <p class="muted">"This is a general starter plan. "
                    <button on:click=move |_| app.show(Screen::Ask { original: task_name.clone() })>"List its parts instead"</button>
                </p>
            }
        })}
        <ol class="steps">
            {move || {
                let list = steps.get();
                let shown = if all.get() { list.len() } else { 1 };
                list.into_iter().take(shown).enumerate().map(|(i, (text, minutes))| view! {
                    <li>
                        <textarea rows="2" aria-label=format!("Step {}", i + 1) prop:value=text
                            on:input=move |ev| steps.update_untracked(|s| s[i].0 = event_target_value(&ev))></textarea>
                        <small>{format!("{minutes} min")}</small>
                        <button aria-label="Remove step" on:click=move |_| steps.update(|s| { s.remove(i); })>"\u{d7}"</button>
                    </li>
                }).collect_view()
            }}
        </ol>
        {move || (!all.get()).then(|| view! {
            <button on:click=move |_| all.set(true)>{format!("Show all {} steps", steps.with(Vec::len))}</button>
        })}
        <div class="row">
            <button class="primary" on:click=move |_| {
                let list = steps.get_untracked();
                if !list.is_empty() {
                    app.show(Screen::Focus(FocusSpec { steps: list, routine: None, task }));
                }
            }>"Start"</button>
            <button on:click=save>"Add to tasks"</button>
        </div>
    }
}

#[component]
pub fn AskScreen(original: String) -> impl IntoView {
    let app = expect_context::<App>();
    let parts = RwSignal::new(String::new());
    let title = original.clone();
    let build = move |_| {
        let list = braindump::split(&parts.get_untracked());
        let refs: Vec<&str> = list.iter().map(String::as_str).collect();
        let support = app.data.with_untracked(|d| d.support);
        match planner::plan_from_parts(&original, &refs, support) {
            Some(plan) => app.show(Screen::Plan { plan, task: None }),
            None => app.say("Add at least one part."),
        }
    };
    view! {
        <button on:click=move |_| app.show(Screen::None)>"\u{2190} Back"</button>
        <h1>{title}</h1>
        <label for="parts">"What are its parts? One per line."</label>
        <textarea id="parts" rows="5" on:input=move |ev| parts.set(event_target_value(&ev))></textarea>
        <button class="primary" on:click=build>"Build my plan"</button>
    }
}
