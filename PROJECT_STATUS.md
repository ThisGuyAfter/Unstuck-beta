# Status (branch `rust-rebuild`)

The Beta 0.3 web app at the repository root is unchanged and is still the only UI.

## Implemented and tested (Rust core + terminal harness)
- Task planner: 15 task types, three support levels, asks instead of guessing
- Tasks: priority, due dates, recurrence, dependencies, gentle suggestion
- Focus session state, brain-dump splitting, routine data model
- Manual-observation room reset logic
- Relevance gate and interface for a future local model
- Versioned JSON backup, Beta 0.3 import, safe file saving

## Partial
- Room Reset: action logic only; no photos, sessions or comparison
- Routines: stored, not yet executable
- Task editing: data model only; no commands for edit/delete in the harness
- Step editing/regeneration: not built

## Not implemented
Leptos UI, WebAssembly build, Tauri app, Windows installer, IndexedDB, SQLite,
local AI, offline service worker for the new app, photo handling, energy check-in,
progress view, shopping lists, reminders.

## Known limits
- Planner is keyword matching over hand-written playbooks. It is not AI.
- English only. The CLI uses the UTC date.
- Windows CI workflow has not been run.
- No Cargo.lock dependencies to review: the core has none.

## Next exact step
On a machine with crates.io access: `rustup target add wasm32-unknown-unknown`,
`cargo install trunk`, add `crates/web` (Leptos, client-side rendering) depending
on `unstuck-core`, and build Home + quick capture + task list backed by
`store::export`/`import` in IndexedDB. Use relative asset paths for Pages.
