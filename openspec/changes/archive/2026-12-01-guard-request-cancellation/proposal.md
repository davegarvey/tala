# Proposal

## Why

The main spec treats declined, answered, cancelled and superseded requests as settled: they leave pending lists and attention, and accept, decline and reply refuse them. `tala resolve` does not follow that rule. It refuses only answered requests, so a sender can mark a declined or superseded request as cancelled, and its delivery state changes from what the recipient decided to `cancelled`. Cancelling an already-cancelled request runs the cancellation again and reports it as a fresh change.

Every other request transition checks the same set of settled states. Cancellation is the one path that does not.

## What Changes

- `tala resolve` cancels only an active request: one that is unanswered, uncancelled, not declined and not superseded.
- Cancelling a declined request fails with `INVALID_OPERATION` and leaves the decline in place.
- Cancelling a superseded request fails with `INVALID_OPERATION` and names the successor, which the sender can cancel instead.
- Cancelling an already-cancelled request succeeds without changing anything or recording another event. The result reports `changed: false`; a cancellation that takes effect reports `changed: true`, as accept and decline already do.

No wire or storage change: `PROTOCOL_VERSION` and the schema are unchanged. The `changed` field is additive.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-messaging`: request cancellation follows the same settled-state rules as request decisions and replies.

## Impact

- Code: `src/store.rs` (`Operation::Resolve`).
- Docs: the agent guide describes which requests can be cancelled.
- Tests: a store test covering accepted, repeated, declined and superseded cancellation.
