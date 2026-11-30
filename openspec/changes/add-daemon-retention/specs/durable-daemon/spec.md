# Spec Delta

## MODIFIED Requirements

### Requirement: Thread-list protocol and storage versions match
The CLI and daemon SHALL use protocol version 13 for lifecycle coordination, thread listing, request decisions, durable wait events, network-window operations, dormant-agent listing and retention settings. The daemon SHALL migrate SQLite schema version 6 to version 7 transactionally while preserving existing identities, messages, and receipts, and SHALL reject incompatible protocol versions before mutation.

#### Scenario: Existing database upgrades in place
- **WHEN** protocol 13 opens a schema version 6 database
- **THEN** it adds request-result timestamps, retention settings and the retention start time transactionally without replacing identity, message or receipt rows

#### Scenario: Incompatible pre-list daemon
- **WHEN** a protocol 12 CLI contacts a protocol 13 daemon or vice versa
- **THEN** Tala reports protocol incompatibility before applying any operation
- **AND** the user is directed to stop an old daemon using its matching binary before upgrading

#### Scenario: Schema migration preserves existing data
- **WHEN** Tala opens a schema version 4 database
- **THEN** it creates and backfills thread-list summaries and access state in a transaction, preserves existing messages and receipts, and records schema version 5

#### Scenario: Release 1.13 daemon
- **WHEN** a protocol 13 CLI finds a running protocol 12 daemon from v3.1.0
- **THEN** it reports `PROTOCOL_MISMATCH` before any operation and directs the user to stop that daemon with its matching binary
