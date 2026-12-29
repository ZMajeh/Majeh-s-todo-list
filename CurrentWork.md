# Current Work Tracker

**Rule**: This file must be kept in sync whenever any action is performed in this session. Whenever I start or complete a task, I will update this file with the current activity, timestamps, and status.

## Session Started: 2026-11-15

### Current Task: Switched OAuth to Implicit Token Flow (`response_type=token`)
- Started at: 2026-12-30
- Status: Implemented & verifying (`cargo check --target wasm32-unknown-unknown`, `cargo test`).
- Notes:
  1. Updated `GOOGLE_CLIENT_ID` in `majeh_todo/src/api/auth/mod.rs` to full `.apps.googleusercontent.com` ID (committed `4eaa742`).
  2. Switched `login.rs` to `response_type=token` (`prompt=select_account`), removed `access_type=offline` and client secret input.
  3. Updated `auth_callback.rs` to parse `#access_token` from URL hash, strip hash via `history.replace_state_with_url`, remove stale `google_client_secret`, check userinfo HTTP status, and drop fake `user@gmail.com` fallback.
  4. Added `History` feature to `web-sys` in `Cargo.toml` and unit tests for hash fragment parsing.

### Detailed Task List (Progress Tracking)

1. **Subtask & Sub-Subtask Tree Lines (`task_list.rs` & `style.css`)** - Completed ✅
2. **Settings & Static Subtask Visibility** - Completed ✅
3. **Main Task Collapse and Expand** - Completed ✅
4. **Subtask Due Date & Priority Alignment in Columns** - Completed ✅
5. **Ellipsis (...) Delete Menu for Main Tasks and Nested Subtasks** - Completed ✅
6. **Build & Validation (`cargo test`, `trunk build`)** - Completed ✅
