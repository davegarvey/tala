# Tasks

## 1. Cancellation guard

- [x] 1.1 Reject cancellation of declined and superseded requests in `Operation::Resolve`, naming the successor
- [x] 1.2 Make repeat cancellation idempotent and report `changed` in the result

## 2. Tests and docs

- [x] 2.1 Store test: accepted, repeated, declined and superseded cancellation, with event counts
- [x] 2.2 Update the agent guide's description of `tala resolve`
