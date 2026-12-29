# Remaining Tasks Breakdown (from remain.md)

## Task 1: Settings & Subtask Add Button Hover/Static Visibility
- [x] Add a settings state / persistence for static subtask visibility (`static_subtask_visibility: bool`, default `false`).
- [x] Add a checkbox in the **Settings** view to toggle static visibility of subtask add buttons and text fields.
- [x] Update task rendering logic so that when `static_subtask_visibility` is `true`:
  - Hover requirements are disabled, and subtask add buttons/text fields are statically visible.
- [x] When `static_subtask_visibility` is `false`:
  - Retain the current hover-based visibility flow.

## Task 2: Main Task Collapse and Expand
- [x] Ensure main tasks support collapsing and expanding (caret / chevron icon toggle in header) as shown in `AppDesktopView.png`.
- [x] Hide/show subtask tree and children recursively when collapsed/expanded.

## Task 3: Subtask Due Date & Priority Alignment in Columns
- [x] Ensure every subtask displays its **Due Date** and **Priority** (with proper badge/flag).
- [x] Align due date and priority columns properly across main tasks and subtasks so the UI maintains a clean table/list structure matching the desktop design.

## Task 4: "..." (Ellipsis) Delete Menu for Main Tasks and Nested Subtasks
- [x] Add a "..." (ellipsis) button at the end of every main task, subtask, sub-subtask, and nested subtasks.
- [x] Implement an LMB-triggered popup menu (like an RMB menu) when clicking "..." with a **Delete** option.
- [x] Implement recursive deletion logic:
  - Deleting a task deletes all its subtasks and nested descendants.
  - Deleting a subtask deletes all its sub-subtasks and nested descendants.
- [x] Ensure state updates trigger re-renders and persist to `localStorage`.

## Task 5: Google Drive Sync Bug (Scheduled for Tomorrow)
- [x] Investigate and fix Google Drive sync issue where `majeh_todo_data.json` is created with 0 bytes upon syncing.
  - Switched Drive v3 `files.update` from `PUT` -> `PATCH` (`uploadType=media`).
  - Switched new file creation to atomic `multipart/related` upload (`uploadType=multipart`).
  - URL-encoded search query, added `resp.ok()` + JSON/empty-body handling (repairs existing 0-byte file), and surfaced errors instead of false success.
  - Used `get_untracked()` in async sync task.

## Task 6: Drive Sync Merge & Sample Task Deduplication (`924847b`)
- [x] Add `#[serde(default)] pub updated_at: i64` to `TodoTask` (UTC epoch ms via `now_timestamp_ms()`) for backward-compatible last-write-wins merge.
- [x] Implement `merge_tasks(local, cloud)` (`local.updated_at > cloud.updated_at` keeps local; tie/legacy `0` -> cloud wins; deterministic sort by `(created_date desc, id asc)`).
- [x] Bump `updated_at` on all task/subtask create & mutation paths in `task_list.rs` and `dashboard.rs`.
- [x] Switch `trigger_sync` to `merge_tasks` and refresh `selected_task` after merge.
- [x] Replace random UUIDs in `load_or_default_tasks()` with fixed deterministic IDs via `default_sample_tasks(today)` (`updated_at: 0`).
- [x] Add 4 unit tests; verify `cargo test` (`10/10`) and `cargo check --target wasm32-unknown-unknown`.
- [x] Commit and push (`924847b`).
- [ ] Rebuild & redeploy latest changes (`924847b`).
- [ ] Pending testing: verify completing a subtask on machine 2 persists after sync and reflects on machine 1.
- [ ] Pending testing: verify fresh machine sample tasks do not duplicate on sync (remove pre-existing old-UUID duplicates from Drive once).
- [ ] Future follow-up: add deletion tombstones so deleted tasks do not re-pull on sync.


