# Spec Delta

## MODIFIED Requirements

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

### Requirement: Existing identities upgrade explicitly
Identities created before handles existed SHALL remain addressable and keep their history until data retention expires them. Their owner SHALL obtain a handle through an explicit `register --reissue=<agt_id>`, a transitional option hidden from help, which SHALL succeed at most once per identity and retire the ID-keyed credential. No handle SHALL be issued implicitly.

#### Scenario: Reissue for an existing identity
- **WHEN** an agent with a protocol 2 identity runs `register --reissue=<its id>`
- **THEN** it receives a handle for the same agent ID and its existing inbox remains intact

#### Scenario: Second reissue refused
- **WHEN** `register --reissue` runs again for an identity that already has a handle
- **THEN** it fails with `IDENTITY_ERROR` and the existing handle remains valid

## ADDED Requirements

### Requirement: Agent dormancy is derived
Tala SHALL treat an agent as dormant when it has unregistered or has not been seen for 30 days. Dormancy SHALL be derived from existing state, SHALL NOT itself delete or change identity, inbox or history, and SHALL clear when an agent that has not unregistered next performs an authenticated operation.

#### Scenario: Agent crosses the dormancy threshold
- **WHEN** 30 days pass since an active agent was last seen
- **THEN** listings report it as dormant

#### Scenario: Dormant agent returns
- **WHEN** a dormant agent that has not unregistered runs any authenticated command
- **THEN** its last_seen updates and it is no longer dormant

#### Scenario: Unregistered agent stays dormant
- **WHEN** an agent has unregistered
- **THEN** it is dormant regardless of when it was last seen
