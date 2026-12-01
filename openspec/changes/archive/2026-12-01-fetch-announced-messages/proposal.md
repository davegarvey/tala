# Proposal

## Why

`tala wait` announces an inbox message and suggests `tala inbox --peek --after=N` to fetch it, but that command returns only messages that are still unread. If any other consuming read under the same identity acknowledges the message in between, the suggested fetch returns nothing, the cursor does not move, and the unread count drops. The agent never sees the text, and nothing tells it why (issue #166).

This is reproducible. With an orphaned `tala inbox --wait` running for agent `b` beside `tala wait --only=inbox`, a request to `b` produced the wait notification `[2] direct_request (inbox)`. The background consumer received message 2, and the suggested peek returned `"messages":[]` with `next_after` unchanged, `unread` down from 2 to 1 and `open_requests` still 2. These are the symptoms in the issue. Orphaned background processes are common in agent harnesses, which start shells, lose track of them and compact their context, so this is not a contrived case.

The listener loop in `docs/agent-guide.md` makes the same assumption explicitly ("With one inbox reader"): it acknowledges with `--limit=N` and relies on no other reader acknowledging in between. The background wait is Tala's main delivery path. A path that can lose an announced message without any error undermines every other guarantee.

## What Changes

- `tala inbox` gains `--through=<id>`. With `--after=N --through=M`, it reads the closed window of messages delivered to the agent with IDs in (N, M], whether or not they have been received. Each message reports whether it was already received, when and how. A consuming window read acknowledges only the unread messages in that window. Without `--through`, inbox behaviour is unchanged.
- `tala wait` suggests a closed-window fetch for the inbox messages it announced: `tala inbox --peek --after=<inbox before> --through=<last announced inbox ID>`. The command it suggests therefore always returns every message it announced.
- Each receipt records how the message was received: `inbox`, `inbox_wait`, `reply_wait` (a `send --wait` or `inbox --wait --reply-to` that consumed a correlated reply) or `reply` (replying acknowledges the parent). Message output and `tala status --message=<id>` report this as `received_via` beside `received_at`, so an unexpected consumer can be diagnosed.
- The listener loop in the guide acknowledges with the same closed window rather than `--limit=N`, and the guide warns against running a consuming `tala inbox --wait` as a background listener beside `tala wait`.
- `PROTOCOL_VERSION` is bumped, because the inbox operation gains fields and message output gains `received_via`. Storage gains a migration that adds the receipt column.

No command or flag is removed. Existing output fields keep their meaning.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-messaging`: inbox reads gain closed windows that include received messages, and receipts record how they were made.
- `agent-cli`: the unified background wait suggests a closed-window fetch that returns every announced inbox message.
- `agent-attention`: the non-acknowledging wait guarantee changes from "a following peek shows the message as unread" to "the suggested fetch returns the message, reporting its receipt state".

## Impact

- Code: `src/models.rs` (`Operation::Inbox` gains `through` and `wait`; `PROTOCOL_VERSION`; message `received_via`); `src/store.rs` (window query across direct messages and board deliveries, receipt provenance in `acknowledge_delivery`, storage migration); `src/cli.rs` (`--through` flag, wait's `next.inbox` command, text rendering of received messages).
- Wire and storage: protocol bump. As after any protocol change, stop the running daemon before replacing the binary. The storage migration is additive. Messages received before it report `received_via: null`.
- Docs: README, `docs/agent-guide.md` (listening loop and listening topic), bundled guide text.
- Tests: an integration test reproducing #166 with a second consumer between wait and fetch; window-read unit tests for direct messages and board deliveries.
