# Design

## Context

`stop_daemon` reads daemon.json, probes the daemon and, if it is live, calls `compatible()`, which fails on a protocol difference. `stop_instance` then sends `Rpc { protocol_version: PROTOCOL_VERSION, operation: Stop }`. The daemon's store rejects any request whose protocol version differs from its own before it applies the operation, so even without the client check the old daemon would refuse the new binary's Stop.

## Decisions

### Send Stop with the daemon's protocol version

`stop_instance` uses `info.protocol_version` from daemon.json. The daemon then accepts the request as its own protocol. This relies on the Stop request being encoded identically across protocol versions: `{"protocol_version":N,"request_id":"…","credential":null,"operation":{"op":"stop"}}`. That has held since protocol 2, and the daemon's identity check (`x-tala-instance`) still prevents stopping the wrong process.

Alternatives considered:

- A version-independent stop endpoint (for example `POST /stop`). It would be cleaner for future releases but does nothing for daemons already running, which is the case in #164.
- Signalling the recorded PID. The lifecycle rules forbid it: a PID can be reused, and a signal bypasses the stop generation.

If a future protocol changes the Stop encoding, the daemon will reject the request; `tala stop` then reports the daemon's reason rather than a bare timeout. That future change should add a stable stop endpoint at the same time.

### Keep the lifecycle path unchanged

Only the compatibility gate is removed. Stop acceptance, the startup barrier, instance targeting and the wait for the lifetime lock are unchanged, so a cross-version stop has the same linearisability as a same-version one. Lifecycle state files have not changed format between protocol 13 and 14.

### One shared hint

All local mismatch errors (client check, daemon store, network-management handler, daemon startup) use `PROTOCOL_MISMATCH_HINT`. The remote mismatch keeps its own hint, because a client cannot stop a remote daemon; the fix there is to install the same release on both machines.

### No automatic replacement

A waiter could stop the old daemon itself and start a new one. It does not, because the daemon is shared by every agent in the home: stopping it ends their waits with exit code 5 and the new daemon may migrate the database. An agent should not trigger that as a side effect of waiting. The hint makes the explicit step a single command.

## Risks

- A user runs an old CLI against a newer daemon and follows the hint. The old binary still has the compatibility gate, so `tala stop` fails as before; installing the current release fixes it. This direction is rare because releases replace the binary in place.
