# Tasks

## 1. Reproduce the failure

- [x] 1.1 Add an integration test in `tests/` that runs `tala wait --only=inbox` and a consuming `tala inbox --wait` for one agent, sends a request, and runs wait's suggested `next.inbox` command. Verify that it fails on `main`: the suggested fetch returns no messages, `next_after` is unchanged, and the message is received.

## 2. Storage and wire

- [x] 2.1 Add storage migration 7 → 8 (`received_via TEXT` on `messages` and `board_deliveries`) and bump `SCHEMA_VERSION`. Verify with a migration test that opens a version 7 database containing received and unread messages, and checks that `received_at` is preserved and `received_via` is NULL.
- [x] 2.2 Add `through: Option<u64>` and `wait: bool` to `Operation::Inbox`, add `received_via` to message output and the `COLUMNS` select, and bump `PROTOCOL_VERSION` to 14. Verify with `cargo test` and the protocol-mismatch test, which still reports the new version.

## 3. Receipt provenance

- [x] 3.1 Give `acknowledge_delivery` a `via` argument, written atomically with `received_at` only when the message is unread, and derive it per design D3 for inbox, inbox wait, correlated-reply wait and reply. Verify with store unit tests for each path, including that a later window read or reply leaves the first `received_at` and `received_via` unchanged.
- [x] 3.2 Report `received_via` in `tala status --message=<id>` in JSON and text output. Verify with a test where a consuming `inbox --wait` receives a message and status reports `inbox_wait`.

## 4. Closed inbox windows

- [x] 4.1 Implement the window query for direct messages and board deliveries in (after, through], including received messages, with `--limit`, `next_after` and `has_more`, and with `--reply-to` as an extra filter. Verify with store tests for the mixed unread/received, board delivery, other-agent exclusion and pagination scenarios in the `agent-messaging` delta.
- [x] 4.2 Make a consuming window read acknowledge only unread messages in the window, and keep request-ID replay returning the original batch. Verify with a store test that replays a consuming window request and gets the same response without new receipts.
- [x] 4.3 Add `--through=<id>` to `tala inbox` (with `--peek` and consuming reads; rejected with `--wait`), rejecting `through < after` with `USAGE_ERROR` (exit 2) before contacting the daemon. Verify with CLI tests for the invalid window and for `--help` listing the flag.
- [x] 4.4 Render already-received window messages in text format with their age and `received_via` (design D5). Verify with a text-output test.

## 5. Wait's fetch command

- [x] 5.1 Make `tala wait` emit `next.inbox` as `tala inbox --peek --after=<inbox before> --through=<highest announced inbox ID>` in JSON and text output, including when the inbox page has `has_more`. Verify that the integration test from 1.1 now passes, and add a test for the truncated-page case.

## 6. Documentation

- [x] 6.1 Update `docs/agent-guide.md`: the listener loop acknowledges with `--after="$INBOX" --through="$LAST"` and drops the single-reader assumption, the listening topic warns against a background consuming `inbox --wait` beside `tala wait`, and the requests section explains `received_via`. Verify that the guide tests pass and `tala guide listening` shows the new loop.
- [x] 6.2 Update the README inbox paragraph for `--through` and `received_via` (the release pipeline writes `CHANGELOG.md`). Verify by running the documented commands against a `target/debug/tala` build with an isolated `TALA_HOME`.

## 7. Integration check

- [x] 7.1 Run `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test`. Then repeat the manual reproduction from the proposal with an isolated `TALA_HOME`, and verify that the suggested fetch returns the message with `received_via: "inbox_wait"`.
- [x] 7.2 Sweep the main specs, README and guide for remaining statements that a following peek always shows an announced message as unread, or that the listener assumes one inbox reader, and correct them in this change.

## Workflow follow-up

- Sync the delta specs into `openspec/specs/` and archive the change on the feature branch, in the same PR as the implementation.
- After merging, install the release per `AGENTS.md`. It is a protocol bump, so stop the daemon with the old binary first, and report that active `tala wait` calls end with exit code 5.
- Close issue #166 with a link to the PR.
