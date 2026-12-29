# Current Work Tracker

**Rule**: This file must be kept in sync whenever any action is performed in this session. Whenever I start or complete a task, I will update this file with the current activity, timestamps, and status.

## Session Started: 2026-11-15

### Current Task: Drive Sync Overwrite Fix & Fixed Sample Task IDs (`924847b`)
- Started at: 2026-12-30
- Status: Committed & pushed (`924847b`); **pending live multi-machine testing** ⏳
- Notes:
  1. Added `#[serde(default)] pub updated_at: i64` (UTC epoch ms via `now_timestamp_ms()`) to `TodoTask` in `majeh_todo/src/components/task_list.rs` (backward-compatible w/ legacy Drive/localStorage JSON defaulting to `0`).
  2. Added `merge_tasks(local, cloud)` (last-write-wins by `updated_at`: `local.updated_at > cloud.updated_at` keeps local; tie/legacy `0` -> cloud wins; deterministic sort by `(created_date desc, id asc)`).
  3. Bumped `updated_at` across all task/subtask create & mutation paths in `task_list.rs` and `dashboard.rs`.
  4. Updated `trigger_sync` in `majeh_todo/src/pages/dashboard.rs` to use `merge_tasks` and refresh `selected_task` after merge.
  5. Extracted `default_sample_tasks(today)` with fixed deterministic IDs (`sample-build-website`, `sample-write-project-docs`, `sample-plan-vacation-trip`, `sample-setup-sync-engine`, `sample-learn-rust-leptos`, + fixed `sample-...-sub-...` IDs) and `updated_at: 0`.
  6. Added 4 unit tests; verified `cargo test` (`10 passed; 0 failed`) and `cargo check --target wasm32-unknown-unknown` (passed).

### Pending / Next
- [ ] Rebuild & redeploy latest commit (`924847b`)
- [ ] Live multi-machine test: create task + subtask on machine 1 -> sync -> sync machine 2 -> complete subtask on machine 2 -> sync -> verify completion preserved on Drive & machine 1
- [ ] Live multi-machine test: fresh machine with default sample tasks -> sync -> verify no new duplicates created (note: clean up pre-existing old-UUID sample duplicates in Drive once)
- [ ] Follow-up (not yet implemented): deletion tombstones (deleting a task on one machine can still re-pull from Drive/other machine on sync)

### Detailed Task List (Progress Tracking)

1. **Subtask & Sub-Subtask Tree Lines (`task_list.rs` & `style.css`)** - Completed ✅
2. **Settings & Static Subtask Visibility** - Completed ✅
3. **Main Task Collapse and Expand** - Completed ✅
4. **Subtask Due Date & Priority Alignment in Columns** - Completed ✅
5. **Ellipsis (...) Delete Menu for Main Tasks and Nested Subtasks** - Completed ✅
6. **Build & Validation (`cargo test`, `trunk build`)** - Completed ✅
7. **Google Drive 0-Byte Sync Fix (`d2900f6`)** - Completed ✅
8. **Google OAuth Full Client ID & Implicit Token Flow (`4eaa742`, `556163b`)** - Completed ✅
9. **Drive Sync Merge LWW & Fixed Sample Task IDs (`924847b`)** - Implemented & Pushed ✅ | Live Testing Pending ⏳
