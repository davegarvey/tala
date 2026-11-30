# Tasks

## 1. Schema and protocol

- [x] 1.1 Add migration 6→7 adding `rpc_results.created_at` defaulted to the migration time, a `settings(key, value)` table and `retention_starts_at` set to migration time plus 7 days (creation time for a new store), set `SCHEMA_VERSION` to 7, and verify with store tests that a schema 6 fixture keeps identities, messages and receipts and records `user_version=7`, and that a new store's expiry starts at creation
- [x] 1.2 Record `created_at` on every new request result and verify a unit test reads a non-zero timestamp after a mutating operation
- [x] 1.3 Bump `PROTOCOL_VERSION` to 13 and verify the existing protocol-mismatch tests pass with 12↔13

## 2. Retention selection and deletion

- [x] 2.1 Confirm from the store code how board posts, board replies, handoff grants, cross-thread completions and supersessions record thread and references, and add fixtures for each shape; verify with a store test that asserts the stored shapes the deletion relies on
- [x] 2.2 Add settings accessors for `thread_idle`, `thread_max_age` and `agent_expiry` (days or `never`, absent meaning default 14, 30 and 90); verify with store tests for defaults, overrides, `never` and resetting to default
- [x] 2.3 Implement read-only selection of expirable threads (idle with no unread or open request; past maximum age regardless), projects and agents as specified, honouring `retention_starts_at`; verify with store tests for each scenario in the data-retention spec, including an active long-running thread, an unread thread between the two windows, an agent with retained history under `never`, an agent owning a retained project and the grace period
- [x] 2.4 Implement batched deletion (at most 100 threads or 1,000 bookkeeping rows per transaction) that clears retained references to deleted messages, removes dependent rows, summaries, messages, projects and agents; verify with store tests that `PRAGMA foreign_key_check` is empty, deleted text is absent from history, search, thread list and board, and a retained request answered from a deleted thread keeps its completion without a link
- [x] 2.5 Add expiry of request results older than 7 days, wait events older than 30 days and expired thread-list snapshots with their cursors; verify with store tests using aged rows, including a retried request ID within and after the window and a wait resumed from a cursor older than every retained event

## 3. Background sweep

- [x] 3.1 Spawn the sweep in the daemon 60 seconds after start and every 6 hours, reading settings on each run, recording the time and counts in `settings` and logging them to `daemon.log`; verify with a daemon test (shortened intervals under test configuration) that a sweep runs and records counts, that a settings change applies at the next sweep without restart, and that a forced failure is logged while a concurrent client request succeeds

## 4. Dormant agents

- [x] 4.1 Add `AGENT_DORMANT_AFTER` (30 days), a derived `dormant` field on agent records, and a `current|dormant|all` filter with an across-page `hidden.dormant` count to the agents operation; verify with store tests covering unregistered, aged and recently seen agents, and pagination with hidden agents between pages
- [x] 4.2 Verify with a store test that a time-dormant agent becomes current after any authenticated operation and an unregistered agent stays dormant
- [x] 4.3 Add `tala agents --dormant` and `--all` (mutually exclusive), JSON `hidden.dormant` and a text hint naming the inclusion flags; verify with e2e tests for each mode in both formats

## 5. Retention commands

- [x] 5.1 Add `RetentionShow` (no identity, allowed from any client) and `RetentionSet` (no identity) operations; add `RetentionSet` to a loopback-only predicate generalising `is_network_management` and used by `network_rpc`; verify with an API test that a network-window `RetentionSet` is refused with `REMOTE_MODE` before any change and `RetentionShow` succeeds
- [x] 5.2 Make `RetentionSet` validate values (whole days of at least 1, `never`, `default`), store them atomically and return the new settings with the counts the selection from 2.3 would delete; verify with store tests for valid, invalid and partial updates
- [x] 5.3 Add `tala retention show` and `tala retention set [--thread-idle=…] [--thread-max-age=…] [--agent-expiry=…]`, refusing `set` without options (exit 2) and in a connected home with `REMOTE_MODE`, with text and JSON rendering; verify with e2e tests for show, set, reset to default, no options and a connected home

## 6. Documentation

- [x] 6.1 Update `tala guide` (quickstart line and identity topic) to state that Tala is not storage, give the default windows and name `tala retention`; describe dormancy; verify the guide length test still passes
- [x] 6.2 Update command help and README for `retention` and `agents --dormant|--all`; verify the clean-help e2e test lists `retention show` and `retention set` under `tala retention`

## 7. Integration

- [x] 7.1 Run `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test`, and verify all pass
- [x] 7.2 Against a copy of a real home, run the upgraded daemon and confirm the migration, that the first sweep deletes no conversations during the grace period, the `tala agents` defaults, and the counts `tala retention set` previews; record the observed counts in the PR description

## Workflow follow-up

- `add-harness-connectors` also modifies the `agent-cli` requirement "Complete clean command surface". Whichever change syncs second must rebase its MODIFIED block on the synced text so neither change's commands or scenarios are lost.
- When syncing, update the `project-lifecycle` Purpose, which still promises access to older project history.
- Sync delta specs into `openspec/specs/` and archive the change on the feature branch, in the same PR as the implementation. Release as `feat!:` and describe the retention defaults and grace period in the release notes.
- After merge, install the release per `AGENTS.md`, noting the protocol bump, the start of retention and the changed `tala agents` default when reporting.
