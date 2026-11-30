# data-retention Specification

## Purpose
Defines how long Tala keeps conversations, identities and internal bookkeeping. Tala is a bridge for present coordination, not a store of record, so it expires data that coordination no longer needs on windows the user can lengthen or disable.

## Requirements

### Requirement: Idle threads expire
Tala SHALL delete a thread, including its messages, board posts, receipts, request state and events, when its latest message is older than the thread idle window, no recipient has an unread message in it and it has no open request. The default thread idle window SHALL be 14 days.

#### Scenario: Idle thread is deleted
- **WHEN** a thread's latest message is 15 days old, every message has been read and no request in it is open, and the retention sweep runs with default settings
- **THEN** the thread no longer appears in history, search, the thread list or the board

#### Scenario: Unread thread is kept past the idle window
- **WHEN** a thread's latest message is 20 days old and its recipient has not read it
- **THEN** the retention sweep keeps the thread

#### Scenario: Open request keeps a thread past the idle window
- **WHEN** a thread's latest message is 20 days old and a request in it is still open
- **THEN** the retention sweep keeps the thread

#### Scenario: Active thread is kept
- **WHEN** a thread started 60 days ago and its latest message is 2 days old
- **THEN** the retention sweep keeps the whole thread

### Requirement: Threads expire at a maximum age
Tala SHALL delete a thread when its latest message is older than the thread maximum-age window, whether or not it has unread messages or open requests. The default thread maximum-age window SHALL be 30 days.

#### Scenario: Abandoned unread thread is deleted
- **WHEN** a thread's latest message is 31 days old and its recipient never read it
- **THEN** the retention sweep deletes the thread with default settings

### Requirement: Deleting a thread leaves no dangling references
When Tala deletes a thread, it SHALL clear references from retained messages to the deleted messages and SHALL leave the store with no foreign-key violations.

#### Scenario: Retained request answered from a deleted thread
- **WHEN** a request was completed with an answer in another thread and only the answer's thread expires
- **THEN** the request remains with its completion recorded and no linked answer

### Requirement: Dormant agents and empty projects expire
Tala SHALL delete a dormant agent whose last activity is older than the agent-expiry window, when no retained message, thread membership, board delivery, handoff grant or open request refers to it and it owns no retained project. Tala SHALL delete a project record when its last activity is older than the agent-expiry window and every agent registered for it is eligible for deletion. The default agent-expiry window SHALL be 90 days.

#### Scenario: Long-dormant agent is deleted
- **WHEN** an agent has not been seen for 91 days and none of its threads is retained
- **THEN** the retention sweep deletes the agent and `tala agents --all` no longer lists it

#### Scenario: Deleted agent's handle
- **WHEN** an agent uses a handle whose agent was deleted
- **THEN** Tala fails with `IDENTITY_ERROR` and directs it to register again

#### Scenario: Agent with retained history is kept
- **WHEN** thread maximum age is `never` and a 100-day-dormant agent has a retained thread
- **THEN** the retention sweep keeps the agent

#### Scenario: Project expires with its last agents
- **WHEN** every agent registered for a project is eligible for deletion and the project has had no activity for 91 days
- **THEN** the retention sweep deletes the project record and those agents, and a later registration for that project creates it again with the new agent as owner

### Requirement: Retention windows are configurable
The thread idle, thread maximum-age and agent-expiry windows SHALL each accept a whole number of days of at least 1, `never` or `default`. `never` SHALL disable that rule. `default` SHALL restore the built-in value, including any future change to it. Settings SHALL be stored in the home's database and apply to every daemon start.

#### Scenario: Keep conversations indefinitely
- **WHEN** a user sets thread idle and thread maximum age to `never`
- **THEN** no retention sweep deletes any thread

#### Scenario: Lengthen a window
- **WHEN** a user sets thread maximum age to 365
- **THEN** threads are deleted by that rule only after 365 days without a message

#### Scenario: Restore a default
- **WHEN** a user sets agent expiry to `default`
- **THEN** `tala retention show` reports 90 days as the default value

#### Scenario: Invalid window
- **WHEN** a user sets a window to 0, a negative number or a non-numeric value other than `never` or `default`
- **THEN** Tala fails with a usage error and the settings are unchanged

### Requirement: Retention settings are visible and changed locally
Tala SHALL report the effective windows, whether each is the default, the fixed bookkeeping windows, when conversation and agent expiry starts and the last sweep's time and counts to any client without an identity. Changing settings SHALL require no identity, SHALL be accepted only on the loopback listener of the daemon that owns the home, and SHALL report how many threads and agents the next sweep would delete under the new settings.

#### Scenario: Show retention
- **WHEN** an agent runs `tala retention show`
- **THEN** Tala reports each window with its source, the bookkeeping windows, the expiry start time and the last sweep result

#### Scenario: Preview the effect of a change
- **WHEN** a user lowers thread maximum age to 7 days
- **THEN** the result reports the numbers of threads and agents the next sweep would delete

#### Scenario: Change settings over a network window
- **WHEN** a client connected through a network window sends a retention change
- **THEN** the daemon refuses it with `REMOTE_MODE` without changing settings

#### Scenario: Change settings from a connected home
- **WHEN** a user runs `tala retention set` in a home connected to a remote daemon
- **THEN** the CLI fails with `REMOTE_MODE` and directs the user to run it on the host

### Requirement: Expiry starts after an upgrade grace period
A store upgraded from an earlier schema SHALL NOT have threads, agents or projects deleted by retention until 7 days after the upgrade. A newly created store SHALL apply retention from creation.

#### Scenario: First sweep after upgrade
- **WHEN** a store with 60-day-old threads is upgraded and the daemon sweeps a minute later
- **THEN** no thread, agent or project is deleted and `tala retention show` reports when expiry starts

#### Scenario: Grace period ends
- **WHEN** 7 days have passed since the upgrade and settings are unchanged
- **THEN** the next sweep applies the thread and agent rules

### Requirement: Idempotent results expire after a retry window
Tala SHALL keep each recorded request result for at least 7 days after it was recorded and MAY delete it afterwards. A request ID whose recorded result has been deleted SHALL be treated as a new request. This window SHALL NOT be configurable.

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
Tala SHALL keep each durable wait event for at least 30 days after it was created and MAY delete it afterwards. A wait whose event cursor precedes deleted events SHALL return the retained events after that cursor without error. This window SHALL NOT be configurable.

#### Scenario: Old event cursor after expiry
- **WHEN** an agent resumes `tala wait` with an event cursor older than any retained event
- **THEN** the wait returns the retained events after that cursor and reports no error

### Requirement: Retention sweep runs in the background
The daemon SHALL run the retention sweep shortly after start and at least once every 24 hours while running, using the settings current at each run. The sweep SHALL delete in bounded transactions, SHALL NOT fail client requests, SHALL record and log the counts it deleted, and on failure SHALL log the error and retry at the next interval.

#### Scenario: Sweep failure does not affect clients
- **WHEN** a retention sweep fails because the store is busy
- **THEN** the daemon logs the failure, client requests continue to succeed, and the next sweep retries

#### Scenario: Setting change takes effect without restart
- **WHEN** a user changes a window while the daemon is running
- **THEN** the next sweep applies the new window
