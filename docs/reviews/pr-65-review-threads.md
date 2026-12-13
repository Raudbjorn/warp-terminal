# PR #65 Review Thread Triage

Per-PR triage report for the review threads left on pull request #65,
"Add Conn: a read-only re-entry panel for CLI-agent sessions (from stjarnstrom/warp)".

- PR: 65 - <https://github.com/Raudbjorn/warp-terminal/pull/65>
- Branch: `feat/conn-reentry-panel`
- Base branch: `master`
- Head SHA (triaged against): `5e567f888c657ad6dcb37e4a6d459c4546ccec92`
- Base SHA: `d8e714a9cd9cdea9ef3456cc602c13ee4c7c6f87`
- Unresolved threads triaged: 29

## Threads

| Thread | Reviewer | Location | Finding | Verdict | Change |
| --- | --- | --- | --- | --- | --- |
| PRRT_kwDOS9RIU86yW-7K | gemini-code-assist | app/src/conn/mod.rs:512 | Falling back to scanning the whole projects directory does a try_exists per entry, which can slow the background executor. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yW-8y | tessl-reviewer | crates/conn/src/lib.rs:220 | adopt_story treats an empty or answered story as covering every live event up to the read time, hiding prompts the transcript lacks. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yW-85 | tessl-reviewer | app/src/conn/mod.rs:583 | Each refresh re-reads and re-parses the whole transcript, so per-pane CPU and allocation cost grows with session history. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yXAO7 | copilot-pull-request-reviewer | app/src/conn/mod.rs:384 | READ_INTERVAL only throttles hook-triggered reads and never schedules the next one, so the panel stays on a stale snapshot. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yXAPD | copilot-pull-request-reviewer | app/src/workspace/view.rs:5841 | Conn never sets pane_group.right_panel_open, so keyboard navigation skips the visible Conn panel and its plan viewer. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybqnK | chatgpt-codex-connector | crates/conn/src/lib.rs:226 | A Failed entry is marked covered by the transcript read, so in_flight drops it and the panel loses the error type and message. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybqnM | chatgpt-codex-connector | app/src/workspace/view.rs:23605 | Right-region helpers ignore Conn, so next and previous pane navigation wraps past the visible sidebar and its plan viewer. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybqnO | chatgpt-codex-connector | app/src/workspace/view.rs:26270 | The cross-window jump resets only the source panel mode, so the destination window keeps showing the All sessions overview. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybsFb | copilot-pull-request-reviewer | app/src/conn/mod.rs:548 | The immediate and grace reads share one through value, so a late-finishing immediate read can overwrite the flushed answer. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybsF0 | copilot-pull-request-reviewer | app/src/workspace/view.rs:25771 | The new arm uses EditorLayout but its import is gated behind local_fs, so builds without that feature fail to resolve it. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybsF_ | copilot-pull-request-reviewer | crates/conn/src/lib.rs:250 | Prompt timestamps are compared against turn.last_activity, so an already answered prompt stays in flight and duplicates its chapter. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6b | coderabbitai | app/src/conn/mod.rs:21 | The Conn module is compiled for wasm but its tokio imports are not gated, so the wasm build of warp fails to resolve them. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6g | coderabbitai | app/src/conn/mod.rs:373 | Finished and waiting events each start a full delayed transcript read, so overlapping reads of a large file scale with event count. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6j | coderabbitai | app/src/conn/mod.rs:375 | Nothing schedules a transcript re-read on the documented cadence while a turn runs, leaving the panel on the last event's story. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6m | coderabbitai | app/src/conn/mod.rs:747 | NeedsInput records an asked-you entry but leaves the status as Working instead of ConnStatus::NeedsYou. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6p | coderabbitai | app/src/conn/project.rs:27 | Two checkouts sharing a directory basename resolve to one project name, so the overview groups unrelated sessions together. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6q | coderabbitai | app/src/pane_group/pane/terminal_pane.rs:412 | detach forgets only the top stacked view, so a lower view keeps its Conn session after the pane closes. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6s | coderabbitai | app/src/workspace/view.rs:1225 | right_panel_by_pane entries are never removed when a pane or tab closes, so the map grows for the workspace session. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby60 | coderabbitai | app/src/workspace/view.rs:4651 | restore_right_panel_for_tab stores Code Review in the window-wide right_panel_content, so tabs without saved state open it wrongly. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby65 | coderabbitai | app/src/workspace/view.rs:5833 | Conn sets right_panel_content but not right_panel_open, so the keyboard right-region helpers never target the Conn panel. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby67 | coderabbitai | app/src/workspace/view.rs:23605 | The ClosePanel arm checks only the left and right panels, so Conn stays open when close_panel runs inside it. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6- | coderabbitai | app/src/workspace/view.rs:26270 | The cross-window selection clears only the source panel's mode choice, so a destination panel keeps its manual All sessions choice. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby6_ | coderabbitai | app/src/workspace/view/vertical_tabs.rs:6995 | conn_session_story_lines returns None when the story has no turn, so the hover card drops the prompt line the panel shows. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby7A | coderabbitai | app/src/workspace/view/vertical_tabs.rs:7075 | ToolComplete does not trigger a read within READ_INTERVAL, so the running step row keeps showing the previous step as current. | PENDING | PENDING |
| PRRT_kwDOS9RIU86yby7D | coderabbitai | crates/conn/src/lib.rs:215 | Both reads share one through value and adopt_story accepts equal ones, so a late immediate read can replace the flushed story. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybzc7 | coderabbitai | app/src/conn/mod.rs:347 | A SessionStart can change session.project without emitting a ConnModelEvent, so an open overview keeps the stale project. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybzc- | coderabbitai | app/src/workspace/view.rs:25768 | The OpenConnPlan arm uses EditorLayout, whose only import sits behind the local_fs feature gate, so the build fails without it. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybzdE | coderabbitai | crates/conn/src/lib.rs:310 | ConnSession::push never evicts Prompt entries, so retained prompts grow without bound for long-lived sessions. | PENDING | PENDING |
| PRRT_kwDOS9RIU86ybzdH | coderabbitai | crates/warp_terminal/src/focus_env.rs:49 | Launcher environment markers are matched case-sensitively, so a differently cased marker on Windows is not filtered out. | PENDING | PENDING |

## Duplicate findings

Seven groups describe the same underlying defect. In each group one thread is
primary and the others restate it.

### Group 1: Conn is not treated as an open right region for keyboard focus

Primary: PRRT_kwDOS9RIU86yby65.
Duplicates: PRRT_kwDOS9RIU86yXAPD, PRRT_kwDOS9RIU86ybqnM.

All three report that opening Conn sets `right_panel_content` but leaves
`pane_group.right_panel_open` false, so `has_right_region`,
`focus_right_region_entry`, and `current_focus_region` never route keyboard
focus to `conn_panel_view`. The primary thread is the most complete: it names
every affected helper and the resulting `FocusRightPanel` no-op.

### Group 2: Cross-window jumps leave the destination Conn mode choice intact

Primary: PRRT_kwDOS9RIU86ybqnO.
Duplicate: PRRT_kwDOS9RIU86yby6-.

Both report that the cross-window selection path clears only the source
workspace's `mode_choice`, while the destination window keeps an explicit
"All sessions" choice and stays on the overview instead of the selected story.
The primary thread explains why: the destination is focused through
`handle_pane_navigation_event`, which calls `Workspace::focus_pane` directly and
skips `follow_focused_pane`.

### Group 3: The new EditorLayout usage is behind the local_fs feature gate

Primary: PRRT_kwDOS9RIU86ybzc-.
Duplicate: PRRT_kwDOS9RIU86ybsF0.

Both report that the `OpenConnPlan` arm references `EditorLayout` while the
only import of that name in `app/src/workspace/view.rs` sits behind
`#[cfg(feature = "local_fs")]`, so builds without that feature fail to resolve
it. The primary thread pins the exact import lines and notes that only the
import needs to change.

### Group 4: No paced transcript re-read is scheduled while a turn runs

Primary: PRRT_kwDOS9RIU86yby6j.
Duplicates: PRRT_kwDOS9RIU86yXAO7, PRRT_kwDOS9RIU86yby7A.

All three report that `READ_INTERVAL` only throttles reads that a hook event
triggers and that nothing schedules the next read, so a long tool call leaves
the panel, tab row, and hover card on the story from the last event. The third
thread in this group reports the same root cause through the stale running-step
row and proposes an alternative remedy, so it is kept as a duplicate of the
same defect rather than a separate finding.

### Group 5: A late-finishing read can overwrite a newer adopted story

Primary: PRRT_kwDOS9RIU86ybsFb.
Duplicate: PRRT_kwDOS9RIU86yby7D.

Both report that the immediate and grace-period reads share one `through`
value and that `adopt_story` accepts an equal value, so an immediate read that
captures older content but resolves last replaces the flushed answer with stale
narration. The duplicate names the same defect from the `adopt_story` side and
suggests comparing the dispatch sequence before adopting.

### Group 6: The coverage boundary claims live events the transcript does not represent

Primary: PRRT_kwDOS9RIU86yW-8y.
Duplicates: PRRT_kwDOS9RIU86ybqnK, PRRT_kwDOS9RIU86ybsF_.

All three report the same rule defect: `adopt_story` computes `story_through`
from the last turn's outcome and then `in_flight` treats every live entry at
or before that boundary as covered, even when the transcript does not contain
it. The two duplicates are concrete instances of that rule: a `Failed` entry
loses its error type and message, and a prompt that the story already contains
stays in flight and duplicates its chapter.

### Group 7: Transcript read and parse work is unbounded per pane

Primary: PRRT_kwDOS9RIU86yW-85.
Duplicate: PRRT_kwDOS9RIU86yby6g.

Both report that the refresh path does not bound transcript work as sessions
grow. The primary reports the per-refresh cost of re-reading and re-parsing the
entire file, and the duplicate reports the same unbounded growth from the
delayed-read path, where each `finished` or `waiting` event starts another full
read without coalescing.

## Verification

- `cargo check -p warp --bin warp-oss --features gui` -- PENDING
- `cargo test -p conn` -- PENDING
- `cargo test -p warp --lib conn` -- PENDING
- `cargo test -p warp_terminal focus_env` -- PENDING
- `cargo fmt -p warp -p conn -p warp_terminal -- --check` -- PENDING
- `gh-resolve list -j 65 -r Raudbjorn/warp-terminal` -- PENDING

## Notes

- Every thread in this report was read against the source at head SHA
  `5e567f888c657ad6dcb37e4a6d459c4546ccec92`; the thread bodies are quoted and
  summarized, not re-validated against a later head.
- The bot reviewers (coderabbitai, copilot-pull-request-reviewer,
  gemini-code-assist, chatgpt-codex-connector, tessl-reviewer) need no reply
  comment before a thread is resolved.
- This report is ASCII only: no smart quotes, no em dashes, no emoji.
