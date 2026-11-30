# Design

## Context

All state lives in one SQLite store per home (`src/store.rs`, schema version 6, WAL, `foreign_keys=ON`). Nothing is deleted today except lazily expired thread-list snapshots and derived per-thread state. Relevant tables:

- `messages(thread, sender, recipient, project, reply_to, answered_by, supersedes, created_at, …)`: direct and board messages; `project` is set for board posts only.
- `thread_summaries(thread, kind, board_project, latest_message_at, …)`, with `thread_conversation_participants`, `thread_handoff_grants`, `thread_list_access`, `thread_unread` and `thread_open_requests` cascading from it.
- `participants`, `board_deliveries`: thread membership and board receipts.
- `rpc_results(request_id, canonical, response)`: one row per mutating request, kept forever, with no timestamp.
- `agent_events(agent, type, message, created_at, …)`: durable wait events, read by client-side cursor.
- `agents(active, last_seen, …)`: `active=0` after unregister.
- `projects(project, owner_agent, closed, last_activity)`: created when the first agent registers for a project.

The daemon has no periodic task. Loopback-only operations (network management) are refused in `network_rpc` with `REMOTE_MODE`. The web viewer reads SQLite directly. There is no settings mechanism: behaviour is fixed in code or chosen per command.

## Goals / Non-Goals

**Goals:**

- Keep the store proportional to current coordination, not to the age of the home.
- Make the default agent listing reflect live peers.
- Let a user keep data longer, or indefinitely, without code changes.
- Never delete data a user has not had a chance to protect.

**Non-Goals:**

- A manual purge command. Expiry covers the need; a user who wants something gone sooner can shorten a window.
- Shrinking the database file. SQLite reuses freed pages, so the file stops growing; `VACUUM` is not worth an exclusive lock at current sizes.
- Deleting user-chosen selector files or private handle files under `handles/`. Tala does not record selector paths, and handle files are keyed by a hash it cannot map back to agents.
- Secure erasure. Deleted pages may persist until reused; backups and snapshots are outside Tala's control.
- Per-project or per-thread retention, pinning, or export.
- Viewer changes beyond showing less data.

## Decisions

### 1. Tala is not storage

Expiry is the default, not an opt-in. The guide tells agents to commit anything durable elsewhere. Retention applies to every agent's data equally; no agent can protect a thread from expiry.

### 2. Threads are the unit of conversation expiry

Deleting individual messages would leave partial threads and broken references inside them. A thread expires as a whole, judged by its latest message time (`thread_summaries.latest_message_at`).

Two windows apply:

- **Idle** (default 14 days): the thread's latest message is older than the window, no recipient has an unread message in it (`thread_unread`, undelivered `board_deliveries`) and it has no open request (`thread_open_requests`).
- **Maximum age** (default 30 days): the thread's latest message is older than the window, regardless of unread or open state. This is the hard ceiling that bounds growth when an agent disappears with an unread inbox.

A thread that receives a message at least once every 30 days is never deleted. Coordination threads are short, so this is accepted rather than adding message-level expiry.

### 3. Deleting a thread

In one transaction per batch: clear references from retained messages to deleted messages (`reply_to`, `answered_by`, `supersedes` set to null), delete wait events, board deliveries and participants for the deleted messages and threads, delete the thread summary (cascading its dependent rows), then delete the messages. Request results are left to their own 7-day expiry; their responses may still embed deleted text until then, which is accepted.

A retained request whose answer was deleted therefore loses its `answered_by` link. Only a cross-thread completion (`complete --answered-by`) can create this case.

### 4. Agent and project expiry

An agent is expirable when it is dormant (decision 6), its `last_seen` is older than the agent-expiry window (default 90 days), and no retained message, participant row, board delivery, handoff grant or open request refers to it. A project record is expirable when its `last_activity` is older than the agent-expiry window and every agent registered for it is expirable. Expirable projects are deleted first, then expirable agents that own no retained project. An agent that owns a retained project is kept.

With default windows, an agent unseen for 90 days has no retained messages, because every thread expires within 30 days of its last message. With `--thread-max-age=never`, agents with retained history are kept, so history never refers to a deleted agent.

A deleted agent's handle fails with the existing `IDENTITY_ERROR`; the agent must register again. Registering for a deleted project creates it again with the new agent as owner.

### 5. Bookkeeping: fixed windows

Migration 6→7 adds `rpc_results.created_at INTEGER NOT NULL DEFAULT <migration time>`. Results expire after 7 days: clients reuse a request ID only when retrying within one invocation, and message deduplication (`UNIQUE(sender,key)`) separately protects late send retries. Wait events expire after 30 days; cursors are client-side and already tolerate missing events. Expired thread-list snapshots are swept too. These windows are not configurable: lengthening them has no user benefit and shortening them breaks retries and wait loops.

### 6. Dormancy is derived and fixed

`dormant = active = 0 OR last_seen <= now − 30 days`, computed at read time, with a constant `AGENT_DORMANT_AFTER` mirroring `PROJECT_STALE_AFTER`. The agents operation gains a `current|dormant|all` filter, records gain `dormant: bool`, and `hidden.dormant` counts omitted agents across every page, mirroring `hidden` in `project list`. Authenticated operations already update `last_seen`, so a time-dormant agent becomes current again when it acts. Dormancy only hides; deletion follows the separate agent-expiry window. It is not configurable because it changes only a default listing.

### 7. Configurable windows stored in the database

Three windows are configurable: `thread_idle`, `thread_max_age` and `agent_expiry`. Each is a whole number of days (minimum 1) or `never`. Migration 6→7 adds `settings(key TEXT PRIMARY KEY, value TEXT NOT NULL)`. An absent key means the default, so `default` deletes the key and future default changes reach users who never overrode them.

Storing settings in the database, rather than environment variables or a config file, means the windows apply whichever client starts the daemon, survive restarts, and are read by the sweep on each run with no reload. Environment variables were rejected because the daemon is started by whichever CLI call happens to arrive first, so the effective windows would vary by caller.

No cross-window constraint is imposed. A maximum age shorter than the idle window simply makes the idle rule redundant.

### 8. `tala retention show|set`

`tala retention` is an administration group, consistent with `project` and `network`.

- `show` needs no identity and is allowed from any client, including a connected home. It returns each window's effective value and whether it is the default, the fixed bookkeeping windows, when conversation expiry starts (decision 9), and the last sweep's time and deleted counts.
- `set [--thread-idle=…] [--thread-max-age=…] [--agent-expiry=…]` needs no identity, requires at least one option, and is loopback-only: refused over a network window and in a connected home with `REMOTE_MODE`, through a generalised `is_loopback_only` predicate. It returns the new settings and how many threads and agents the next sweep would delete under them. Changes take effect at the next sweep.

Requiring no identity matches the trust boundary: anyone who can reach the loopback daemon can already read or modify the SQLite file. Requiring an identity would block a user whose agents have all expired.

Lowering a window can make many threads eligible at once. `set` reports the count rather than demanding `--confirm`, because the change is to a setting, not an immediate deletion, and can be reverted before the next sweep.

### 9. Upgrade grace period

Migration 6→7 records `retention_starts_at = migration time + 7 days` in the settings table. Thread and agent expiry do nothing before that time; bookkeeping expiry runs immediately. Without the grace period, the first sweep after upgrading would delete every conversation older than 30 days within a minute of the daemon starting, before a user could read the release notes or run `retention set`. Newly created stores have no history to protect and set `retention_starts_at` to their creation time.

### 10. Background sweep

A spawned task runs 60 seconds after daemon start and every 6 hours. It reads the settings, selects expired rows and deletes in bounded transactions of at most 100 threads, or 1,000 rows of each bookkeeping table, so it never holds the write lock for long. After each run it records the time and counts in the settings table and logs them to `daemon.log`; failures are logged and retried next interval. Selection queries are shared with `retention set`'s preview.

### 11. Version bumps

New operations change the wire contract: `PROTOCOL_VERSION` 12→13. Schema 6→7 adds the request-result timestamp, the settings table and `retention_starts_at`. The `durable-daemon` version requirement still names protocol 11; this change corrects it to 13. MODIFIED blocks keep existing scenario names ("Incompatible pre-list daemon", "Release 1.13 daemon") with updated versions.

## Risks / Trade-offs

- [An agent relies on old history] → the guide states that Tala is not storage; `retention show` makes the windows visible; a user can set `never`. Released as `feat!:` with the change described.
- [Upgrade deletes old conversations] → 7-day grace period, reported by `retention show` and in the release notes.
- [A thread is deleted with unread messages] → only by the maximum-age ceiling, after 30 days without a message, when its recipient has evidently stopped reading.
- [A long-idle agent's handle stops working] → only after 90 days of dormancy; registering again is cheap and the old identity had no retained history.
- [A harness scans `tala agents` for a long-idle peer] → `hidden.dormant` and the text hint name `--all`; exact-ID addressing is unchanged until expiry.
- [Any local process can change retention] → loopback only, consistent with the existing trust boundary; the response states what will be deleted.
- [A suspended client retries a request after more than 7 days] → treated as new; sends remain deduplicated by message key.
- [Board threads or cross-thread references have shapes the deletion does not expect] → task 2.1 verifies stored shapes with fixtures before the deletion is written, and tests check `PRAGMA foreign_key_check`.

## Migration Plan

Upgrade follows the install procedure in `AGENTS.md`: stop the old daemon with its own binary, install, then start. Migration 6→7 runs transactionally on first open. Conversation and agent expiry starts 7 days later; a user who wants to keep history runs `tala retention set --thread-idle=never --thread-max-age=never` within that time. Rollback to protocol 12 is not supported once a store is at schema 7, consistent with earlier schema bumps.
