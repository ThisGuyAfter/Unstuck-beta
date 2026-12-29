# Changelog

- Room Reset: photo, then the whole editable plan, then one job at a time.
- Optional bigger vision model (SmolVLM-500M). In trials it mostly named furniture and could not place items reliably, so it only adds hints.

- Every task now gets a plan without follow-up questions (action-type plans, then a general one).
- Room Reset is one job at a time; photo findings are optional hints, no boxes.
- Home offers tools for starting, choosing, overwhelm, avoidance, lateness, forgetting and switching.

## 0.4.0 (unreleased) — Rust core

- New dependency-free Rust core and terminal harness.
- Fixed in the new planner: email tasks getting the paperwork plan, "unpack" getting the packing plan, "Just a nudge" dropping steps, filler plans for unknown tasks.

## Beta 0.3 — Rebuild

- Replaced the clunky stacked-card flow with a cleaner responsive workspace and compact navigation.
- Clarified support settings and made each level change task granularity.
- Rebuilt task decomposition around domain-specific task templates; photo-library tasks no longer receive household-cleaning steps.
- Added optional on-device text generation and image captioning with transparent fallbacks.
- Added a guided room reset workflow, room-specific checklists, and before/after photo comparison.
- Added one-step-at-a-time plan navigation, optional focus timer, flexible estimates, brain dump, routines, local task inbox, and JSON backup/restore.
- Kept the app local-first with no account, API key, backend, or hosted inference.
