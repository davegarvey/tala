# Spec Delta

## Purpose

Defines what Tala keeps indefinitely, what internal bookkeeping it expires automatically, and how a user deliberately and locally deletes a closed project's conversations.

## ADDED Requirements

### Requirement: Conversation history is retained until explicitly purged
Tala SHALL retain messages, board posts, threads, receipts, request decisions and agent identities indefinitely. No automatic process, setting or elapsed time SHALL delete them; only an explicit project purge SHALL do so.

#### Scenario: Old history survives retention sweeps
- **WHEN** a message and its thread are a year old and the daemon runs its retention sweep
- **THEN** `tala history` and `tala search` still return them subject to the existing visibility rules

### Requirement: Idempotent results expire after a retry window
Tala SHALL keep each recorded request result for at least 7 days after it was recorded and MAY delete it afterwards. A request ID whose recorded result has been deleted SHALL be treated as a new request.

#### Scenario: Retry within the window
- **WHEN** a client repeats a request ID and payload 1 hour after the original succeeded
- **THEN** Tala returns the original result without repeating the mutation

#### Scenario: Request ID reused after the window
- **WHEN** a request ID's recorded result is more than 7 days old and the retention sweep has run
- **THEN** a request with that ID is processed as a new request

#### Scenario: Results recorded before the upgrade
- **WHEN** the daemon upgrades a store containing results with no recorded time
- **THEN** each is treated as recorded at the time of the upgrade and kept for at least 7 days afterwards

### Requirement: Durable wait events expire after 30 days
Tala SHALL keep each durable wait event for at least 30 days after it was created and MAY delete it afterwards. A wait whose event cursor precedes deleted events SHALL return the retained events after that cursor without error.

#### Scenario: Old event cursor after expiry
- **WHEN** an agent resumes `tala wait` with an event cursor older than any retained event
- **THEN** the wait returns the retained events after that cursor and reports no error

### Requirement: Retention sweep runs in the background
The daemon SHALL run the retention sweep shortly after start and at least once every 24 hours while running. The sweep SHALL NOT fail or delay client requests beyond a single bounded transaction; a sweep failure SHALL be logged and retried at the next interval.

#### Scenario: Sweep failure does not affect clients
- **WHEN** a retention sweep fails because the store is busy
- **THEN** the daemon logs the failure, client requests continue to succeed, and the next sweep retries

### Requirement: Purge applies only to closed projects
`project purge` SHALL delete conversations only for a project that exists and is closed. For an open or unknown project it SHALL fail without deleting anything.

#### Scenario: Purge an open project
- **WHEN** a user runs `tala project purge <project> --confirm` for an open project
- **THEN** Tala fails with `PROJECT_OPEN`, deletes nothing and directs the owner to close the project first

#### Scenario: Purge an unknown project
- **WHEN** a user runs `tala project purge` for a project Tala has no record of
- **THEN** Tala fails with `PROJECT_NOT_FOUND` and deletes nothing

### Requirement: Purge previews by default
`project purge` without `--confirm` SHALL report what a confirmed purge would delete and retain, and SHALL change nothing. With `--confirm` it SHALL delete the same set and report the counts deleted.

#### Scenario: Dry run
- **WHEN** a user runs `tala project purge <project>` for a closed project
- **THEN** Tala reports the numbers of threads, messages and board posts it would delete and mixed-project threads it would keep, with the confirming command, and the store is unchanged

#### Scenario: Confirmed purge
- **WHEN** a user runs `tala project purge <project> --confirm` for a closed project
- **THEN** Tala deletes the reported set in one transaction and returns the counts deleted

### Requirement: Purge scope
A purge SHALL delete the project's board posts and every direct thread whose messages were all sent from that project, with their receipts, request state and events. It SHALL keep agent identities, any thread that includes a message sent from another project and any thread a retained message references, and remove the project record.

#### Scenario: Thread confined to the project
- **WHEN** a closed project's agents exchanged a direct thread only among themselves
- **THEN** a confirmed purge deletes that thread and its messages

#### Scenario: Cross-project thread is kept
- **WHEN** a direct thread contains messages sent from the purged project and from another project
- **THEN** a confirmed purge keeps the whole thread and counts it as retained

#### Scenario: Referenced thread is kept
- **WHEN** a thread confined to the purged project is referenced by a message in a retained thread
- **THEN** a confirmed purge keeps the referenced thread and counts it as retained

#### Scenario: Identities survive purge
- **WHEN** a confirmed purge completes
- **THEN** the project's agents remain listed (as dormant where applicable) and addressable by exact ID, and the project no longer appears in `tala project list --all`

### Requirement: Purge is local and needs no identity
`project purge` SHALL require no agent identity and SHALL be accepted only from the loopback listener of the daemon that owns the home. It SHALL be refused over a network window and from a home connected to a remote daemon.

#### Scenario: Purge over a network window
- **WHEN** a client connected through a network window sends a purge
- **THEN** the daemon refuses it with `REMOTE_MODE` before reading or changing project data

#### Scenario: Purge from a connected home
- **WHEN** a user runs `tala project purge` in a home connected to a remote daemon
- **THEN** the CLI fails with `REMOTE_MODE` and directs the user to run it on the host

#### Scenario: Purge after the owner is gone
- **WHEN** the owner of a closed project has unregistered or lost its handle
- **THEN** a local user can still purge the project without selecting an identity
