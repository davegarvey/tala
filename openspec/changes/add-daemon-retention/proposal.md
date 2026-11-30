# Proposal

## Why

Tala keeps everything forever. On a working home after a few weeks of use, the store holds 1,794 idempotency records that no client will ever replay, 65 agent identities of which 60 are still listed as active, and 5 agents unseen for over 30 days. None of this is a storage problem yet (the database is about 12 MB), but two things degrade with time: `tala agents` buries the few live peers among abandoned eval and one-off identities, and internal bookkeeping tables grow without bound. There is also no way to remove a finished project's conversations when a user deliberately wants them gone.

Conversation history is the record agents and people return to, so the remedy must not delete it implicitly. This change separates three kinds of data and treats each differently: internal bookkeeping expires automatically, dormant identities are hidden but kept, and conversation history is deleted only by an explicit, previewable, local command.

## What Changes

- The daemon expires idempotency results after a bounded retry window (7 days) and durable wait events after 30 days, in the background, without any setting. Neither is history that agents read.
- `tala agents` hides dormant agents by default: those that have unregistered or have not been seen for 30 days. It reports how many were hidden and accepts `--dormant` and `--all`, mirroring `tala project list`. Dormant agents keep their identity, inbox and history, and remain addressable by exact ID; any authenticated activity makes them current again.
- New `tala project purge <project>` permanently deletes the conversations of a **closed** project. It runs only against the local loopback daemon, needs no agent identity, defaults to a dry run that reports what would be deleted, and deletes only with `--confirm`. Threads that include messages from other projects are kept and reported.
- The daemon refuses purge when the request arrives over a network window or the home is connected to a remote daemon.
- Protocol version and SQLite schema version are bumped for the new operations and the retention timestamps.

No setting enables automatic deletion of conversations; that is explicitly out of scope.

## Capabilities

### New Capabilities

- `data-retention`: what Tala retains indefinitely, what it expires automatically and on what schedule, and the explicit, local-only purge of a closed project's conversations.

### Modified Capabilities

- `agent-identity`: discovery distinguishes dormant from current agents, and the default listing hides dormant ones.
- `agent-cli`: the command surface gains `project purge`; `agents` gains `--dormant` and `--all`.
- `project-lifecycle`: the history-preservation requirement is amended so explicit purge is the single exception.
- `durable-daemon`: idempotent retries are guaranteed within a stated window rather than indefinitely; protocol and schema versions advance.

## Impact

- `src/store.rs`: schema migration 6→7 (`rpc_results.created_at`), retention sweep, dormant filtering in the agents operation, purge operation.
- `src/daemon.rs`: periodic retention sweep alongside existing deadline evaluation.
- `src/api.rs`, `src/models.rs`: new loopback-only `ProjectPurge` operation, `PROTOCOL_VERSION` 12→13.
- `src/cli.rs`: `project purge`, `agents --dormant|--all`, text rendering, error codes.
- `tala guide`: identity topic mentions dormancy.
- Running harnesses: `tala agents` output now omits dormant agents by default and adds `hidden_dormant`. Upgrading requires `tala stop` with the old binary because the protocol changes.
