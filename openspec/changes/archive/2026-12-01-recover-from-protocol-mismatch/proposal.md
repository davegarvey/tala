# Proposal

## Why

After an upgrade that changes `PROTOCOL_VERSION`, the old daemon keeps running. Every command from the new binary then fails with `PROTOCOL_MISMATCH`, including `tala wait`, so background waiters in every harness stop working. The recovery advice is "Stop the old daemon with its matching binary, then retry" (issue #164).

That advice often cannot be followed. Installing a release replaces the old binary in place, so the matching binary no longer exists. The new binary refuses to stop the old daemon, because `tala stop` checks protocol compatibility before it sends Stop. `tala status` reports `Daemon: running (incompatible)` and the error code, but its text output gives no fix. The user is left to find the PID and kill the process by hand. That bypasses the lifecycle generation that stop exists to maintain.

This was reproduced with a v4.0.0 (protocol 13) daemon and a protocol 14 binary in an isolated home: status showed no fix, and the new binary's `tala stop` failed with `PROTOCOL_MISMATCH`.

## What Changes

- `tala stop` stops a live local daemon of any protocol version. It sends the Stop request with the daemon's protocol version, which daemon.json records, and keeps the usual lifecycle coordination: accept stop, target the instance, wait for its lifetime lock.
- Local `PROTOCOL_MISMATCH` errors share one hint: run `tala stop` with this binary, then retry. The next command starts a matching daemon. The hint warns that stopping ends every agent's active waits.
- `tala status` with an incompatible daemon reports `daemon_protocol_version` and `fix: "tala stop"` in JSON. Text output adds the problem and the fix beneath the diagnostic code. Any status error with a hint now shows that hint in text.
- If the daemon refuses Stop, `tala stop` reports the daemon's reason in its `STOP_TIMEOUT` message instead of a bare timeout.

Waiters do not replace an incompatible daemon automatically. Stopping a shared daemon ends every agent's waits and can migrate the database, so it stays an explicit action.

No wire or storage change: `PROTOCOL_VERSION` and the schema are unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `durable-daemon`: any release can stop an incompatible local daemon through the normal stop lifecycle, and mismatch errors direct the user to do so.
- `agent-cli`: status explains an incompatible daemon and its fix in both formats.

## Impact

- Code: `src/client.rs` (`stop_daemon`, `stop_instance`), `src/models.rs` (shared hint), `src/store.rs`, `src/api.rs`, `src/daemon.rs` (hints), `src/cli.rs` (status JSON and text).
- Docs: README upgrade notes no longer require the matching binary.
- Tests: an end-to-end test that stops a fake older daemon with the new binary and checks the protocol version it receives; a status text test for the fix line.
