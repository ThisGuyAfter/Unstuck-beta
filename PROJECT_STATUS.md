# Status (branch `rust-rebuild`)

The live site is still the old web app on `main`.

## Implemented and tested
- Rust core (unit and behaviour tests, run in CI)
- Leptos web app: capture, today, tasks (edit, repeat, dependencies), breakdown at three
  support levels, focus mode, routines, progress, room reset with before/after photos,
  export/import, IndexedDB storage, Beta 0.3 migration, offline cache.
  Browser-tested in headless Chromium at phone width.
- CI builds the web app (published to the `web-preview` branch) and the Windows app.

## Partial
- Windows app: builds and is attached to a private draft release; never run on a real machine
- Room reset: on-device OWL-ViT detection (about 160 MB first download). Tested in CI on
  sample photos; hit-and-miss (findings on 1 of 4). Not tested on iPhone. Photos not in backups
- Step regeneration: by switching support level, not per step

## Not implemented
AI task breakdown, SQLite (desktop uses the webview's IndexedDB), shopping lists, reminders,
accessibility audit, iOS Safari and desktop-width testing.

## Next exact step
Run the Windows installer and try the web build on an iPhone; fix what turns up.
Then see BACKLOG.md.
