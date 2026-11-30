# Proposal

## Why

Tala is a communication bridge for coordination that is happening now, not a record. Agents that need to keep something should commit it to the repository or store it elsewhere. Tala nevertheless keeps everything forever. On a working home after a few weeks of use, the store held 1,794 idempotency records that no client will ever replay, 65 agent identities of which 60 were still listed as active, and 5 agents unseen for over 30 days. The database is only about 12 MB, but `tala agents` buries the few live peers among abandoned eval and one-off identities, every table grows without bound, and keeping old conversations invites agents to treat Tala as storage.

This change makes Tala forget what coordination no longer needs. Conversations expire automatically once idle, with a hard ceiling on age, and dormant identities are hidden and later deleted. Defaults suit present-tense coordination; a user who wants to keep data longer can lengthen or disable each window.

## What Changes

- **BREAKING (behaviour)**: the daemon deletes conversation threads automatically. A thread expires 14 days after its last message unless it still has unread messages or open requests, and in every case 30 days after its last message. History and search return only retained threads.
- Dormant agents (unregistered, or unseen for 30 days) are hidden from `tala agents` by default, which reports how many it hid and accepts `--dormant` and `--all`, mirroring `tala project list`. A dormant agent unseen for 90 days, with no retained messages and owning no retained project, is deleted; its handle stops working. A project record expires with its last agents.
- Internal bookkeeping expires on fixed windows: request results after 7 days and durable wait events after 30 days.
- A new `tala retention` command group shows the windows and the last sweep (`tala retention show`) and changes them (`tala retention set`). Each of the three user-facing windows (thread idle, thread maximum age, agent expiry) accepts a number of days, `never` or `default`. Settings are stored in the home's database, so they apply whichever binary starts the daemon. Changing them is accepted only on the host's loopback listener.
- To avoid surprise deletion on upgrade, conversation and agent expiry begins 7 days after a store is upgraded; `tala retention show` reports when.
- `tala guide` states that Tala is not storage and describes the retention windows.
- Protocol version 12→13 and SQLite schema version 6→7.

The manual `project purge` command from the earlier draft of this change is dropped: automatic expiry makes it largely redundant, and it carried most of the design's complexity.

## Capabilities

### New Capabilities

- `data-retention`: what Tala expires, when, the configurable windows, the background sweep and the upgrade grace period.

### Modified Capabilities

- `agent-identity`: discovery distinguishes dormant from current agents and hides dormant ones by default; identities, including pre-handle identities, are subject to expiry.
- `agent-cli`: the command surface gains `retention show|set`; `agents` gains `--dormant` and `--all`.
- `project-lifecycle`: closing and staleness still delete nothing, but retention may.
- `durable-daemon`: protocol and schema versions advance.
- `agent-messaging`: explicit send keys deduplicate only while the original message is retained.
- `agent-attention`: wait events and unread messages remain available only until retention expires them.

## Impact

- `src/store.rs`: schema migration 6→7 (`rpc_results.created_at`, a settings table), retention selection and sweep, dormant filtering in the agents operation, retention operations.
- `src/daemon.rs`: periodic retention sweep.
- `src/api.rs`, `src/models.rs`: `RetentionShow` and `RetentionSet` operations, a loopback-only predicate, `PROTOCOL_VERSION` 12→13.
- `src/cli.rs`: `retention show|set`, `agents --dormant|--all`, text rendering, error codes.
- `tala guide`: retention and dormancy.
- Running harnesses: old threads disappear from history, and `tala agents` omits dormant agents by default. Upgrading requires `tala stop` with the old binary because the protocol changes. Released as `feat!:`.
