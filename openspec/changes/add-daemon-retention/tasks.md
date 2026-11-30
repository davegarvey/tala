# Tasks

## 1. Schema and protocol

- [ ] 1.1 Add migration 6→7 adding `rpc_results.created_at` defaulted to the migration time, set `SCHEMA_VERSION` to 7, and verify with a store test that opens a schema 6 fixture, preserves identities, messages and receipts, and records `user_version=7`
- [ ] 1.2 Record `created_at` on every new request result and verify a unit test reads a non-zero timestamp after a mutating operation
- [ ] 1.3 Bump `PROTOCOL_VERSION` to 13 and verify the existing protocol-mismatch tests pass with 12↔13

## 2. Background retention sweep

- [ ] 2.1 Add a store function that deletes, in batches of at most 1,000 rows per transaction, request results older than 7 days, wait events older than 30 days and expired thread-list snapshots with their cursors; verify with a store test using aged rows that only expired rows are removed and messages, receipts and identities are untouched
- [ ] 2.2 Verify with a store test that `wait` resumed from an event cursor older than every retained event returns the retained events without error
- [ ] 2.3 Spawn the sweep in the daemon 60 seconds after start and every 6 hours, logging failures to `daemon.log`; verify with a daemon test (shortened intervals under test configuration) that a sweep runs, and that a forced sweep failure is logged while a concurrent client request succeeds
- [ ] 2.4 Verify with a store test that a request ID retried within the window returns the recorded result and one whose result was swept is processed as new

## 3. Dormant agents

- [ ] 3.1 Add `AGENT_DORMANT_AFTER` (30 days), a derived `dormant` field on agent records, and a `current|dormant|all` filter with an across-table `hidden_dormant` count to the agents operation; verify with store tests covering unregistered, aged, and recently seen agents, and pagination with hidden agents between pages
- [ ] 3.2 Verify with a store test that a time-dormant agent becomes current after any authenticated operation and an unregistered agent stays dormant
- [ ] 3.3 Add `tala agents --dormant` and `--all` (mutually exclusive), JSON `hidden_dormant`, and a text hint naming the inclusion flags; verify with e2e tests for each mode in both formats
- [ ] 3.4 Update `tala guide identity` and command help to describe dormancy and the new flags, and verify the guide length test still passes

## 4. Project purge

- [ ] 4.1 Confirm from the store code how board posts, board replies and handoff grants record project and thread, and add fixtures for each shape; verify by a store test that asserts the stored shapes the purge query relies on
- [ ] 4.2 Implement the purge set computation (candidate threads, reference closure, retained mixed threads) as a read-only function returning counts; verify with store tests for a confined thread, a cross-project thread, a referenced thread and a board with replies
- [ ] 4.3 Implement confirmed purge in one transaction that deletes dependent rows, messages, matching request results and the project record, with `secure_delete` on and a WAL checkpoint after commit; verify with a store test that `PRAGMA foreign_key_check` is empty, counts match the dry run, purged text is absent from history and search, and agents remain
- [ ] 4.4 Reject purge for open (`PROJECT_OPEN`) and unknown (`PROJECT_NOT_FOUND`) projects without change, register both codes in the error list, and verify with store tests and the error-list test
- [ ] 4.5 Add `ProjectPurge` to a loopback-only predicate used by `network_rpc`, refusing it with `REMOTE_MODE`; verify with an API test that a network-window purge is refused before any read
- [ ] 4.6 Add `tala project purge <project> [--confirm]` requiring no identity, refusing a connected home with `REMOTE_MODE`, with text and JSON rendering of the preview and result; verify with e2e tests for dry run, confirm, open project, unknown project and connected home
- [ ] 4.7 Document purge in command help and `tala guide`, stating that it is irreversible, local-only and limited to closed projects; verify help output in the clean-help e2e test lists `project purge`

## 5. Integration

- [ ] 5.1 Run `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test`, and verify all pass
- [ ] 5.2 Against a copy of a real home, run the upgraded daemon, confirm the migration, a sweep, `tala agents` defaults and a purge dry run behave as specified, and record the observed counts in the PR description

## Workflow follow-up

- `add-harness-connectors` also modifies the `agent-cli` requirement "Complete clean command surface". Whichever change syncs second must rebase its MODIFIED block on the synced text so neither change's commands or scenarios are lost.
- Sync delta specs into `openspec/specs/` and archive the change on the feature branch, in the same PR as the implementation.
- After merge, install the release per `AGENTS.md`, noting the protocol bump and the changed `tala agents` default when reporting.
