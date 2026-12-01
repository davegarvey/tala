# Proposal

## Why

The agent-identity spec says an unregistered agent stays dormant, and that dormancy clears on the next authenticated command only for an agent that has not unregistered. The daemon did not follow this. Every authenticated call set `active=1` as well as `last_seen`, so an unregistered handle that ran any command, even `tala inbox` or `tala whoami`, silently became a current agent again.

Unregistering therefore did not hold. The agent reappeared in `tala agents`, direct sends reported it as `not_listening` or `listening` rather than `inactive`, its counterparts' requests stopped counting as stale, and retention treated it as active.

The existing store test did not catch this: it re-ran a command only for the agent that aged into dormancy, not for the unregistered one.

## What Changes

- Authenticated calls update `last_seen` but no longer change `active`. Only `register` creates an active agent, and only `unregister` makes one inactive.
- An unregistered handle can still run commands, such as reading its inbox and history, as before. Doing so does not make it current.

No wire or storage change: `PROTOCOL_VERSION` and the schema are unchanged. Agents that were reactivated this way before the fix stay active; the fix does not rewrite existing rows.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-identity`: the dormancy requirement states that commands run by an unregistered agent leave it inactive.

## Impact

- Code: `src/store.rs` (credential check in `Store::execute`).
- Tests: the store dormancy test re-runs a command as the unregistered agent; a new end-to-end test checks listings and recipient presence after an unregistered agent runs commands.
