mod focus_view;
mod plan_view;
mod platform;
mod room_view;
mod stuck_view;
mod tasks_view;
mod views;

use leptos::prelude::*;
use leptos::task::spawn_local;
use unstuck_core::date::Date;
use unstuck_core::model::AppData;
use unstuck_core::planner::{self, Outcome, Plan};
use unstuck_core::store;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Home,
    Tasks,
    Room,
    Routines,
    More,
}

#[derive(Clone)]
pub struct FocusSpec {
    pub steps: Vec<(String, u32)>,
    pub routine: Option<u64>,
    pub task: Option<u64>,
}

/// A full screen shown over the current tab.
#[derive(Clone)]
pub enum Screen {
    None,
    Plan { plan: Plan, task: Option<u64> },
    Ask { original: String },
    Focus(FocusSpec),
    Stuck(stuck_view::Barrier),
}

#[derive(Clone, Copy)]
pub struct App {
    pub data: RwSignal<AppData>,
    pub tab: RwSignal<Tab>,
    pub screen: RwSignal<Screen>,
    pub message: RwSignal<String>,
    pub room: room_view::Draft,
}

pub fn today() -> Date {
    Date(platform::local_day() as i64)
}

impl App {
    pub fn say(self, text: impl Into<String>) {
        self.message.set(text.into());
    }
    pub fn show(self, screen: Screen) {
        self.message.set(String::new());
        self.screen.set(screen);
        platform::to_top();
    }
    pub fn break_down(self, text: &str, task: Option<u64>) {
        if text.trim().is_empty() {
            self.say("Write the task first.");
            return;
        }
        let support = self.data.with_untracked(|d| d.support);
        self.show(match planner::plan(text, support) {
            Outcome::Planned(plan) => Screen::Plan { plan, task },
            Outcome::NeedsDetail { original, .. } => Screen::Ask { original },
        });
    }
}

#[component]
fn Root() -> impl IntoView {
    let app = App {
        data: RwSignal::new(AppData::default()),
        tab: RwSignal::new(Tab::Home),
        screen: RwSignal::new(Screen::None),
        message: RwSignal::new(String::new()),
        room: room_view::Draft::default(),
    };
    provide_context(app);
    // None while loading; Some(Err) means saved data must not be overwritten.
    let loaded = RwSignal::new(None::<Result<(), String>>);

    spawn_local(async move {
        let result = match platform::idb_get("data").await {
            Err(_) => Err(
                "This browser would not open its storage. Private browsing can cause this."
                    .to_string(),
            ),
            Ok(v) => match v.as_string() {
                Some(text) => store::import(&text).map(Some),
                // First run: bring over data from Beta 0.3 if it is here.
                None => Ok(platform::legacy_state().and_then(|t| store::import(&t).ok())),
            },
        };
        match result {
            Ok(data) => {
                if let Some(data) = data {
                    app.data.set(data);
                }
                loaded.set(Some(Ok(())));
            }
            Err(e) => loaded.set(Some(Err(e))),
        }
    });

    Effect::new(move |_| {
        let text = app.data.with(store::export);
        if matches!(loaded.get(), Some(Ok(()))) {
            spawn_local(async move {
                if platform::idb_set("data", &text).await.is_err() {
                    app.say("Could not save. Export a backup from More.");
                }
            });
        }
    });

    move || match loaded.get() {
        None => {
            view! { <main class="app"><p class="muted">"Opening\u{2026}"</p></main> }.into_any()
        }
        Some(Err(e)) => view! {
            <main class="app">
                <h1>"Your saved data could not be opened"</h1>
                <p>{e}</p>
                <p class="muted">"Nothing has been changed or deleted."</p>
            </main>
        }
        .into_any(),
        Some(Ok(())) => view! { <Shell/> }.into_any(),
    }
}

#[component]
fn Shell() -> impl IntoView {
    let app = expect_context::<App>();
    let tab_button = move |tab: Tab, icon: &'static str, label: &'static str| {
        view! {
            <button
                class:active=move || app.tab.get() == tab
                on:click=move |_| { app.tab.set(tab); app.show(Screen::None); }
            >
                <span aria-hidden="true">{icon}</span>
                {label}
            </button>
        }
    };
    view! {
        <header class="top"><span class="brand">"unstuck"<b>"."</b></span></header>
        <main class="app">
            {move || match app.screen.get() {
                Screen::None => match app.tab.get() {
                    Tab::Home => view! { <views::Home/> }.into_any(),
                    Tab::Tasks => view! { <tasks_view::Tasks/> }.into_any(),
                    Tab::Room => view! { <room_view::Room/> }.into_any(),
                    Tab::Routines => view! { <views::Routines/> }.into_any(),
                    Tab::More => view! { <views::More/> }.into_any(),
                },
                Screen::Plan { plan, task } => view! { <plan_view::PlanScreen plan task/> }.into_any(),
                Screen::Ask { original } => view! { <plan_view::AskScreen original/> }.into_any(),
                Screen::Focus(spec) => view! { <focus_view::FocusScreen spec/> }.into_any(),
                Screen::Stuck(barrier) => view! { <stuck_view::StuckScreen barrier/> }.into_any(),
            }}
        </main>
        <div class="toast" role="status" class:show=move || !app.message.get().is_empty()
            on:click=move |_| app.message.set(String::new())>
            {move || app.message.get()}
        </div>
        <nav aria-label="Main">
            {tab_button(Tab::Home, "\u{2302}", "Home")}
            {tab_button(Tab::Tasks, "\u{2611}", "Tasks")}
            {tab_button(Tab::Room, "\u{25a3}", "Room")}
            {tab_button(Tab::Routines, "\u{21bb}", "Routines")}
            {tab_button(Tab::More, "\u{22ef}", "More")}
        </nav>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    platform::register_worker();
    leptos::mount::mount_to_body(Root);
}
