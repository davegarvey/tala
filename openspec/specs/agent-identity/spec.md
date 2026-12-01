## Purpose

Defines agent identity for reliable local collaboration between distinct coding agents in shared and separate projects.

## Requirements

### Requirement: Independent instances
The system SHALL register distinct agent IDs with name, tool, project checkout and context, even when names or checkouts match. Commands SHALL select identity only through a private handle given with --agent, TALA_AGENT, --agent-file or TALA_AGENT_FILE, never project-local active state.

#### Scenario: Two agents share a checkout
- **WHEN** Claude and Codex register from one checkout
- **THEN** their IDs, handles and inbox state differ and nested directories resolve to the same checkout

### Requirement: Discovery and presence
The system SHALL list registered agents with IDs, context, last_seen, inactivity, dormancy and listening status. The default listing SHALL omit dormant agents and report how many it omitted. Exact IDs SHALL resolve uniquely; ambiguous names SHALL fail with candidate IDs. Unregister SHALL mark an instance inactive without deleting its history; data retention MAY delete the identity and its history later.

#### Scenario: Duplicate names
- **WHEN** two agents have the name codex
- **THEN** addressing codex fails with candidate IDs and an exact ID succeeds

#### Scenario: Dormant agents are omitted by default
- **WHEN** an agent lists agents without inclusion options and one registered agent is dormant
- **THEN** the dormant agent is absent from the list and the result reports one hidden dormant agent

#### Scenario: Dormant agent remains addressable
- **WHEN** an agent sends a message to a dormant agent's exact ID before retention deletes it
- **THEN** Tala queues the message and reports the recipient's presence exactly as it would without dormancy

### Requirement: Private identity handle
`register` SHALL return a private handle, distinct from the public agent ID, that is required to act as that agent. Public IDs SHALL be used only for addressing and display. Supplying a public ID to `--agent` or `TALA_AGENT` SHALL fail with `IDENTITY_ERROR` and a hint explaining the difference. Handles SHALL never appear in messages, listings or other agents' output.

#### Scenario: Public ID cannot select identity
- **WHEN** an agent passes another agent's `agt_` ID from `tala agents` to `--agent`
- **THEN** the command fails with `IDENTITY_ERROR` and no message is sent or consumed

#### Scenario: Handle not disclosed
- **WHEN** any agent lists agents, reads history or searches messages
- **THEN** no output contains another agent's handle

### Requirement: Existing identities upgrade explicitly
Identities created before handles existed SHALL remain addressable and keep their history until data retention expires them. Their owner SHALL obtain a handle through an explicit `register --reissue=<agt_id>`, a transitional option hidden from help, which SHALL succeed at most once per identity and retire the ID-keyed credential. No handle SHALL be issued implicitly.

#### Scenario: Reissue for an existing identity
- **WHEN** an agent with a protocol 2 identity runs `register --reissue=<its id>`
- **THEN** it receives a handle for the same agent ID and its existing inbox remains intact

#### Scenario: Second reissue refused
- **WHEN** `register --reissue` runs again for an identity that already has a handle
- **THEN** it fails with `IDENTITY_ERROR` and the existing handle remains valid

### Requirement: Registration handle save recovery
When registration is committed but saving its private handle fails, Tala SHALL preserve the credential in private storage and report a direct command to issue a handle for the same agent ID.

#### Scenario: Reissue after a handle save failure
- **WHEN** registration succeeds but the new handle file cannot be saved and the private recovery credential is saved
- **THEN** the error identifies the agent and provides `tala register --reissue=<agent-id>` to recover that identity
- **AND** the reissued handle selects the same agent and preserves its history

### Requirement: Private selector file selection
The CLI SHALL accept a protected selector file through global `--agent-file=<path>` or `TALA_AGENT_FILE`. The file SHALL contain exactly one `th_` handle, optionally followed by one LF or CRLF. Tala SHALL verify that selector files are regular files owned by the current user and unreadable by others. It SHALL reject symlinks and reparse points and fail closed when it cannot verify file security.

#### Scenario: Select identity from a protected file
- **WHEN** a user runs an identity-bound command with `--agent-file=<path>` or sets only `TALA_AGENT_FILE`
- **THEN** Tala reads the private handle from the file and performs the command as that identity

#### Scenario: Conflicting selectors
- **WHEN** both explicit CLI selectors are supplied, or both selector environment variables are set without an explicit CLI selector
- **THEN** Tala fails with an identity or usage error instead of choosing one silently

### Requirement: Save selector during registration
`register --save-handle-to=<path>` SHALL create a new protected selector file without replacing an existing path or changing its parent directory's permissions. The path SHALL be valid UTF-8 so Tala can return it without loss; an invalid path SHALL fail before registration. On success Tala SHALL return the file path and selection instruction without returning the private handle.

#### Scenario: Save selector without exposing handle
- **WHEN** registration runs with `--save-handle-to=<path>` and file creation succeeds
- **THEN** Tala creates a protected, create-only selector file and returns its path without returning the private handle

#### Scenario: Non-UTF-8 selector path rejected before registration
- **WHEN** `register --save-handle-to` receives a path that cannot be represented as UTF-8
- **THEN** Tala returns a usage error before creating an agent

### Requirement: External selector save failure recovery
If registration succeeds but saving the requested external selector file fails, Tala SHALL return the usable private handle once and report why selector-file saving failed.

#### Scenario: Selector save failure remains recoverable
- **WHEN** registration succeeds but `--save-handle-to` cannot create the requested file
- **THEN** Tala returns the usable private handle once and reports why selector-file saving failed

### Requirement: Rename the selected identity
The system SHALL allow an agent to rename its authenticated identity in place. A rename SHALL preserve the agent ID, private credential, project context, inbox, messages, and thread memberships. Names SHALL remain non-unique, and recipient resolution SHALL retain its existing exact-ID and ambiguous-name behavior. Renaming to the current name SHALL succeed without changing identity data. Rename SHALL require the current identity credential and SHALL NOT recover or issue a lost handle.

#### Scenario: Rename preserves identity and history
- **WHEN** an agent renames itself using its selected private handle
- **THEN** its ID, credential, project context, messages and thread memberships remain unchanged and its new name appears in identity and agent listings

#### Scenario: Duplicate name remains ambiguous
- **WHEN** an agent renames itself to a name already used by another agent
- **THEN** both identities remain separate, name addressing reports the existing ambiguity error, and exact public IDs still address each identity

#### Scenario: Same name is a no-op
- **WHEN** an agent renames itself to its current name
- **THEN** the operation succeeds with `changed:false` and leaves the identity unchanged

#### Scenario: Rename requires the selected credential
- **WHEN** a rename is sent without a valid selected identity credential or with a blank name
- **THEN** it fails without changing any agent name

#### Scenario: Identical retry returns the recorded result
- **WHEN** the daemon receives the same rename request ID and payload again
- **THEN** it returns the original result without repeating a different mutation
- **AND** reusing that request ID for a different payload fails

### Requirement: Public agent purpose
An agent MAY publish a single-line purpose of at most 160 Unicode scalar values after trimming. Tala SHALL reject control and bidi formatting characters, expose purpose and its update time as nullable public metadata, and never use purpose for identity, recipient resolution, or authorization.

#### Scenario: Purpose is stored and timestamped at registration
- **WHEN** an agent registers with a valid non-empty purpose
- **THEN** the trimmed purpose and its update time are stored and returned with the agent record
- **AND** the purpose does not change its identity, history, or permissions

#### Scenario: Empty registration purpose is absent
- **WHEN** registration omits purpose or supplies whitespace-only purpose
- **THEN** the agent record returns `purpose:null` and `purpose_updated_at:null`

#### Scenario: Purpose validation uses Unicode scalar values
- **WHEN** a purpose contains 160 Unicode scalar values after trimming
- **THEN** Tala accepts it regardless of its UTF-8 byte length
- **AND** the purpose length is measured in Unicode scalar values, not UTF-8 bytes

#### Scenario: Purpose exceeding the scalar limit is rejected
- **WHEN** a purpose contains more than 160 Unicode scalar values after trimming
- **THEN** Tala rejects it

#### Scenario: Control and bidi formatting characters are rejected
- **WHEN** registration or purpose update contains a newline, control character, bidi override, or bidi isolate
- **THEN** Tala rejects the operation without changing stored purpose

#### Scenario: Purpose updates do not change identity or presence
- **WHEN** an agent sets or clears its purpose
- **THEN** only purpose and `purpose_updated_at` change
- **AND** identity, messages, history, and `last_seen` remain unchanged

#### Scenario: Purpose is visible but untrusted
- **WHEN** an agent reads `whoami` or lists peers
- **THEN** the public purpose is returned as descriptive display data
- **AND** Tala does not interpret it as instructions or use it to resolve or authorize agents

#### Scenario: Pre-feature rows have no purpose
- **WHEN** a pre-feature identity is read after the database migration
- **THEN** its purpose and purpose update time are both null and its identity and history are preserved

### Requirement: Agent dormancy is derived
Tala SHALL treat an agent as dormant when it has unregistered or has not been seen for 30 days. Dormancy SHALL be derived from existing state, SHALL NOT itself delete or change identity, inbox or history, and SHALL clear when an agent that has not unregistered next performs an authenticated operation. An authenticated operation by an unregistered agent SHALL update its last_seen but SHALL NOT make it active again.

#### Scenario: Agent crosses the dormancy threshold
- **WHEN** 30 days pass since an active agent was last seen
- **THEN** listings report it as dormant

#### Scenario: Dormant agent returns
- **WHEN** a dormant agent that has not unregistered runs any authenticated command
- **THEN** its last_seen updates and it is no longer dormant

#### Scenario: Unregistered agent stays dormant
- **WHEN** an agent has unregistered
- **THEN** it is dormant regardless of when it was last seen

#### Scenario: Unregistered agent runs a command
- **WHEN** an unregistered agent runs any authenticated command, such as reading its inbox
- **THEN** the command runs and the agent remains inactive and dormant
- **AND** direct sends to it report its presence as `inactive`
