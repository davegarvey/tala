# Design

## Context

All state lives in one SQLite store per home (`src/store.rs`, schema version 6, WAL, `foreign_keys=ON`). Nothing is deleted today except lazily expired thread-list snapshots and derived per-thread state. Relevant tables:

- `rpc_results(request_id, canonical, response)`: one row per mutating request, kept forever, with no timestamp. Responses embed message bodies.
- `agent_events(id, agent, type, message, created_at, detail)`: durable wait events, read by cursor; the daemon does not track cursors.
- `agents(active, last_seen, …)`: `active=0` after unregister; no notion of age-based inactivity.
- `messages`: `project` is set for board posts only; direct messages carry the sender's context JSON, which includes its project. Messages are referenced by `reply_to`, `answered_by`, `supersedes`, handoff grants, board deliveries, open-request and event rows.

The daemon has no periodic task: deadlines are evaluated lazily when a wait or pending operation runs. Loopback-only operations (`Stop`, network management) are refused in `network_rpc` with `REMOTE_MODE`; the CLI refuses `ui` and `network` in a connected home with the same code. `project list` already runs without an identity. The web viewer reads SQLite directly and is unaffected beyond seeing less data after a purge.

## Goals / Non-Goals

**Goals:**

- Bound the growth of bookkeeping that no reader needs.
- Make the default agent listing reflect live peers without losing anyone.
- Give the user one deliberate, previewable way to delete a finished project's conversations.

**Non-Goals:**

- Any automatic or configurable deletion of conversations, identities or projects.
- Shrinking the database file. Freed pages are reused by SQLite, so the file stops growing; `VACUUM` rewrites the whole file under an exclusive lock and is not worth it at current sizes.
- Deleting user-chosen selector files (`--save-handle-to`). Tala does not record their paths and promises never to overwrite them; removing them is the user's decision.
- Pruning private handle files under `handles/`. They are keyed by a hash of the handle, so the daemon cannot map them to agents without the handle.
- Guaranteed secure erasure. Purge makes a best effort (below) but filesystem snapshots and backups are outside Tala's control.
- Viewer changes. The agents view keeps listing every agent.

## Decisions

### 1. Three retention classes, fixed rather than configurable

History is kept until purged; bookkeeping expires on fixed windows; dormancy is derived. Fixed windows avoid a settings surface whose only effect is to let users break retries or wait cursors. A configurable "delete conversations after N days" setting was considered and rejected: it is easy to set wrongly, cannot be undone, and affects data other agents depend on.

### 2. Request results: 7-day window with a new timestamp column

Migration 6→7 adds `rpc_results.created_at INTEGER NOT NULL DEFAULT <migration time>`, so existing rows get a full window after upgrade. Clients reuse a request ID only when retrying within one invocation, typically within seconds; 7 days covers a laptop suspended mid-request with a wide margin. A row-count cap was rejected because a burst of activity could evict a result whose retry is still in flight. Message deduplication (`UNIQUE(sender,key)`) is a separate mechanism and is unaffected, so a late retry of a send is still deduplicated.

### 3. Wait events: 30 days by `created_at`

The daemon cannot know whether every supervisor has consumed an event, because cursors are client-side. Thirty days is far beyond any realistic wait-loop outage, and the existing cursor contract already tolerates replay; deleting below a cursor only means fewer events are returned, never that later ones are hidden.

### 4. Sweep as one background task with batched deletes

A spawned task runs the sweep 60 seconds after daemon start and every 6 hours thereafter (meeting the "at least every 24 hours" requirement even across short daemon lifetimes). Each table is swept in batches of at most 1,000 rows per transaction, so a sweep never holds the write lock for long. Expired thread-list snapshots are swept too, so idle agents' snapshots do not linger until their next listing. Failures are logged to `daemon.log` and retried next interval. Running the sweep only lazily inside client operations was rejected because it would add latency to unrelated requests.

### 5. Dormancy is derived at read time

`dormant = active = 0 OR last_seen <= now − 30 days`, computed in the agents operation like project staleness, with no stored column and no migration. A constant `AGENT_DORMANT_AFTER` mirrors `PROJECT_STALE_AFTER`. Authenticated operations already update `last_seen`, so dormancy clears without extra code. The agents operation gains a filter (`current` default, `dormant`, `all`); `hidden_dormant` counts the omitted agents across the whole table, not just the page, matching `project list`. Each agent record gains `dormant: bool`. Recipient resolution and presence reporting are unchanged.

### 6. Purge is a loopback-only store operation with no identity

`Operation::ProjectPurge { project, confirm }` is added to the set refused by `network_rpc` (generalising `is_network_management` into a `is_loopback_only` predicate) and the CLI refuses it in a connected home with `REMOTE_MODE`, as `ui` does. It takes the canonical project path as a positional argument, resolved the same way `--project` is elsewhere. No credential is required, as the user chose: owners of old projects are often unregistered or have lost their handle, and anyone who can reach the loopback daemon can already read the SQLite file directly. The cost is that any local agent can purge any closed project; the closed-state precondition and dry-run default are the guard against accidents.

### 7. Purge set is computed as a closure

1. Candidate threads: board threads whose messages have `project = P`, plus direct threads in which every message's sender context has `project = P`.
2. Exclude any candidate thread referenced from a retained row (`reply_to`, `answered_by`, `supersedes`, handoff grant) so no foreign key dangles; repeat until stable. Excluded threads are reported as retained.
3. Delete dependent rows (board deliveries, receipts and unread state, open requests, events, participants, thread summaries and access rows, handoff grants), then messages, then the project record, in one transaction. The dry run runs steps 1–2 in a read transaction and returns the counts.

The confirmed purge also deletes request results whose stored response references a purged message ID; the table is bounded to 7 days by decision 2, so a scan is acceptable for a rare command. It runs with `PRAGMA secure_delete=ON` on its connection and performs `wal_checkpoint(TRUNCATE)` afterwards, so deleted text is overwritten in the main file and not left in the WAL.

### 8. Version bumps

New operations change the wire contract, so `PROTOCOL_VERSION` goes 12→13. The schema bump is 6→7 for the request-result timestamp only. The `durable-daemon` version requirement still names protocol 11 although the code is at 12; this change corrects it to 13. OpenSpec requires MODIFIED blocks to keep existing scenario names, so the scenarios named "Incompatible pre-list daemon" and "Release 1.13 daemon" keep those names with updated versions.

## Risks / Trade-offs

- [Harnesses that scan `tala agents` for a long-idle peer no longer see it by default] → `hidden_dormant` and the text hint name `--all`; exact-ID addressing is unchanged. Release as a `feat:` with this called out; it is not a breaking syntax change.
- [Any local process can purge a closed project] → closed-state precondition, dry run by default, `--confirm` required, counts reported; refused over the network.
- [The purge closure keeps more than the user expects when threads cross projects] → the dry run lists retained mixed threads, so the user sees this before confirming.
- [Board replies or handoffs might be stored with a different project or thread shape than assumed] → task 4.1 verifies the stored shapes before the purge query is written, with fixtures for each.
- [A suspended client retries a request after more than 7 days] → treated as new; sends remain deduplicated by message key, and other mutations are either idempotent by state (close, rename to same name) or harmless to repeat.

## Migration Plan

Upgrade follows the install procedure in `AGENTS.md`: stop the old daemon with its own binary, install, then start. Schema migration 6→7 runs transactionally on first open. Rollback to protocol 12 is not supported once a store is at schema 7, which is consistent with earlier schema bumps; the added column is harmless but the older binary rejects the newer `user_version`.
