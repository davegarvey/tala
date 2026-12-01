## ADDED Requirements

### Requirement: Any release stops an incompatible local daemon
`tala stop` SHALL stop a live local daemon of any protocol version through the normal stop lifecycle, sending Stop with the protocol version recorded in the daemon's metadata. Local `PROTOCOL_MISMATCH` errors SHALL direct the user to run `tala stop` with the current binary and warn that stopping ends active waits. Other commands SHALL NOT stop an incompatible daemon.

#### Scenario: New binary stops an old daemon
- **WHEN** a protocol 14 CLI runs `tala stop` while a protocol 13 daemon is live in the same home
- **THEN** it sends Stop with protocol version 13 to that daemon instance
- **AND** it reports success only after that instance exits

#### Scenario: Next command starts a matching daemon
- **WHEN** an incompatible daemon has been stopped
- **THEN** the next command that needs a daemon starts one from the current binary and migrates storage if required

#### Scenario: Waiter does not replace a shared daemon
- **WHEN** `tala wait` finds an incompatible daemon
- **THEN** it fails with `PROTOCOL_MISMATCH` and the recovery hint
- **AND** it does not stop the daemon

#### Scenario: Daemon refuses Stop
- **WHEN** the daemon rejects the Stop request and does not exit before the stop deadline
- **THEN** `tala stop` fails with `STOP_TIMEOUT` and includes the daemon's reason

## MODIFIED Requirements

### Requirement: Thread-list protocol and storage versions match
The CLI and daemon SHALL use protocol version 14 for lifecycle coordination, thread listing, request decisions, durable wait events, network-window operations, dormant-agent listing, retention settings, closed inbox windows and receipt provenance. The daemon SHALL migrate SQLite schema version 7 to version 8 transactionally while preserving existing identities, messages, and receipts, and SHALL reject incompatible protocol versions before mutation, except for the Stop request that a CLI sends with the daemon's own protocol version.

#### Scenario: Existing database upgrades in place
- **WHEN** protocol 14 opens a schema version 7 database
- **THEN** it adds receipt provenance columns transactionally, keeps every existing `received_at`, and reports `received_via` as null for receipts made before the upgrade

#### Scenario: Retention schema upgrade
- **WHEN** Tala opens a schema version 6 database
- **THEN** it adds request-result timestamps, retention settings and the retention start time transactionally without replacing identity, message or receipt rows

#### Scenario: Incompatible pre-list daemon
- **WHEN** a protocol 13 CLI contacts a protocol 14 daemon or vice versa
- **THEN** Tala reports protocol incompatibility before applying any operation
- **AND** the user is directed to run `tala stop` with the current binary, then retry

#### Scenario: Schema migration preserves existing data
- **WHEN** Tala opens a schema version 4 database
- **THEN** it creates and backfills thread-list summaries and access state in a transaction, preserves existing messages and receipts, and records schema version 5

#### Scenario: Release 4.0 daemon
- **WHEN** a protocol 14 CLI finds a running protocol 13 daemon from v4.0.0
- **THEN** it reports `PROTOCOL_MISMATCH` before any operation other than stop and directs the user to run `tala stop` with the current binary
