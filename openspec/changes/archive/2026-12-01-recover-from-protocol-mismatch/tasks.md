# Tasks

## 1. Cross-version stop

- [x] 1.1 Remove the protocol compatibility gate from `stop_daemon` for a live local daemon
- [x] 1.2 Send Stop with the daemon's recorded protocol version in `stop_instance`
- [x] 1.3 Report the daemon's refusal reason when Stop is rejected and shutdown times out

## 2. Recovery guidance

- [x] 2.1 Add a shared `PROTOCOL_MISMATCH_HINT` and use it for every local mismatch error
- [x] 2.2 Add `daemon_protocol_version` and `fix` to status JSON for an incompatible daemon
- [x] 2.3 Print the problem and fix in status text output

## 3. Tests and docs

- [x] 3.1 End-to-end test: the new binary stops a fake older daemon and sends its protocol version
- [x] 3.2 Status test: JSON fields and text fix line for an incompatible daemon
- [x] 3.3 Update README upgrade notes and main specs
