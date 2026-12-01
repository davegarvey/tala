# Design

## Context

See proposal.md (Why) for the failure and its reproduction.

The current state relevant to the fix:

- Only two paths set a receipt: a consuming `Operation::Inbox` (`src/store.rs`, the `!peek` branch) and a reply, which acknowledges its parent. Both go through `acknowledge_delivery`, which updates `messages.received_at` for direct mail or `board_deliveries.received_at` for board deliveries.
- Every inbox read selects with the `UNREAD` predicate. There is no read of messages delivered to an agent that have already been received, apart from `tala history <thread>`, which requires knowing the thread.
- `tala wait` builds its inbox fetch command from `meta.inbox_before` as `tala inbox --peek --after=<cursor>` (`src/cli.rs`). It already knows the IDs it announced.
- Consuming inbox reads are cached by request ID in `rpc_results`, keyed on the canonical operation, so a replayed request returns the batch it acknowledged.
- The guide's listener loop peeks, handles the batch, then acknowledges with `inbox --after=$INBOX --limit=$N`, which is correct only if no other reader acknowledges in between.

## Goals / Non-Goals

**Goals:**

- The fetch command that `wait` suggests returns every message it announced, whatever happened to it in between.
- When a message was consumed elsewhere, the agent and the person debugging can see that it happened and through which kind of read.
- The guide's own loop is correct when another reader exists.

**Non-Goals:**

- Preventing several consuming readers under one identity. `send --wait` legitimately consumes correlated replies while a listener runs, and a lock would turn a lost-notification bug into a blocked-command bug.
- Identifying the process that consumed a message. `received_via` names the kind of read, which is enough to tell an orphaned `inbox --wait` from a reply, without storing process details.
- Changing `wait` to return message bodies.

## Decisions

### D1. A closed window read rather than another way to fetch

`--through=M` bounds the read to IDs in (N, M], and inside that bound received messages are included. The window is exactly the set `wait` announced, so it cannot flood the caller with history. `--through` reads as a pagination bound beside `--after`.

Alternatives considered:

- **Return message bodies in `wait`.** This removes the second step, but agents would then handle messages without acknowledging them. Unacknowledged direct messages trigger delivery-overdue alerts to the sender after five minutes and keep attention counts high. It would also contradict the `agent-cli` rule that wait returns events without bodies.
- **A new `tala show <id>...` command.** This is useful in general, but wait would then suggest two commands: one to read the announced IDs and one to acknowledge them. It also adds a top-level verb for something an inbox window already expresses.
- **Make `--peek --after=N` include received messages.** Plain `tala inbox --peek` uses `after=0`, so it would return every message the agent has ever received. Distinguishing an explicit `--after` from the default is fragile.
- **Report consumed messages in a separate `received` list.** This diagnoses the gap but still forces a second hop through `tala history`.

### D2. Window query

A window read selects direct messages with `recipient=?agent` and board deliveries for `?agent`, with IDs in the range, read or unread, ordered by ID and limited by `--limit`. The existing `UNREAD` predicate is used only when `--through` is absent. A consuming window read calls `acknowledge_delivery` for every returned message. That call already does nothing for received messages, so the first receipt is kept and only unread messages are acknowledged. `next_after` and `has_more` keep their meaning within the window.

`--through` is rejected with `--wait` as a usage error: a window includes received messages, so a waiting window would return at once, and waiting is `tala wait`'s job. `--reply-to` combines with a window as a further filter.

### D3. Receipt provenance

Add a nullable `received_via TEXT` column to `messages` and to `board_deliveries`. `acknowledge_delivery` gains a `via` argument and writes it with `received_at` in the same `UPDATE … WHERE received_at IS NULL`, so the first receipt wins atomically. The daemon derives the value from the operation:

| Operation | `received_via` |
|---|---|
| `Inbox { peek: false, wait: false }` | `inbox` |
| `Inbox { peek: false, wait: true, reply_to: None }` | `inbox_wait` |
| `Inbox { peek: false, reply_to: Some(_) }` (`send --wait`, `inbox --wait --reply-to`) | `reply_wait` |
| `Send` with `reply_to` | `reply` |

`Operation::Inbox` gains `wait: bool`, because the daemon cannot otherwise distinguish a consuming wait's final read from a plain `inbox`. The existing `listening` field is set only for peeking waits, so it cannot be reused for this.

Message JSON adds `received_via` next to `received_at`. For board messages delivered to the reader, inbox reads and `tala status --message` report the reader's own delivery row for both fields.

### D4. Wait's fetch command

`inbox_wait_result` records the highest announced inbox event ID. `next.inbox` becomes `tala inbox --peek --after=<inbox_before> --through=<max announced>`. The listen-again command is unchanged. If an inbox page was truncated (`has_more`), the window still ends at the last announced ID. The next wait announces the rest.

### D5. Text rendering

In text format, a message with a recorded receipt gets a line such as `Received 40s ago via inbox_wait.` In a window read this tells the agent that another process of its own may have acted on it. JSON carries the same facts in `received_at` and `received_via`.

### D6. Versions

- `PROTOCOL_VERSION` 13 → 14. The inbox operation gains `through` and `wait`, and responses gain `received_via`. The CLI already refuses a mismatched daemon.
- Storage `user_version` 7 → 8, adding both columns with `ALTER TABLE … ADD COLUMN`. Existing rows keep `received_at` and get `received_via` NULL. No backfill: guessing the path would be fabricating history.

### D7. Guide loop

The documented loop acknowledges the batch it handled by window, `inbox --after="$INBOX" --through="$LAST"`, where `LAST` is the highest ID in the peeked batch. It drops the "one inbox reader" assumption. The listening topic adds one sentence: do not run a consuming `tala inbox --wait` as a background listener beside `tala wait`. Use `wait` to listen and `inbox` to fetch.

## Risks / Trade-offs

- [An agent handles a message that another of its own processes already handled] → Window output marks received messages and says how. The guide tells agents to check `received_via` before acting on a received request, and `tala pending` shows whether it was answered.
- [Clients built for protocol 13 break] → This is the normal protocol bump procedure. The README and install steps already require stopping the old daemon. Release notes name the new flag.
- [A wide `--through` range scans many rows] → The query uses the existing `inbox(recipient,received_at,id)` index and the `board_deliveries` primary key, and is limited by `--limit`. The window bounds IDs, not rows scanned. An additional `(recipient,id)` index can be added if measurement shows a need.
- [Replay cache returns a stale window] → Consuming window reads are cached under their request ID with `through` in the canonical form, as consuming reads are today. Replays return the batch originally acknowledged, which is the intended idempotency.

## Migration Plan

1. Ship protocol 14 and storage version 8 together. After merging, follow the install steps in `AGENTS.md`: stop the daemon with the old binary, replace it, check `tala status`.
2. Rollback: an older binary refuses storage version 8. Rolling back needs the pre-upgrade database, as with earlier storage migrations, so the release notes say so.
