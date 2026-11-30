# Spec Delta

## MODIFIED Requirements

### Requirement: Discovery and presence
The system SHALL list registered agents with IDs, context, last_seen, inactivity, dormancy and listening status. The default listing SHALL omit dormant agents and report how many it omitted. Exact IDs SHALL resolve uniquely; ambiguous names SHALL fail with candidate IDs. Unregister SHALL mark an instance inactive without deleting its history.

#### Scenario: Duplicate names
- **WHEN** two agents have the name codex
- **THEN** addressing codex fails with candidate IDs and an exact ID succeeds

#### Scenario: Dormant agents are omitted by default
- **WHEN** an agent lists agents without inclusion options and one registered agent is dormant
- **THEN** the dormant agent is absent from the list and the result reports one hidden dormant agent

#### Scenario: Dormant agent remains addressable
- **WHEN** an agent sends a message to a dormant agent's exact ID
- **THEN** Tala queues the message and reports the recipient's presence exactly as it would without dormancy

## ADDED Requirements

### Requirement: Agent dormancy is derived
Tala SHALL treat an agent as dormant when it has unregistered or has not been seen for 30 days. Dormancy SHALL be derived from existing state, SHALL NOT delete or change identity, inbox or history, and SHALL clear when an agent that has not unregistered next performs an authenticated operation.

#### Scenario: Agent crosses the dormancy threshold
- **WHEN** 30 days pass since an active agent was last seen
- **THEN** listings report it as dormant

#### Scenario: Dormant agent returns
- **WHEN** a dormant agent that has not unregistered runs any authenticated command
- **THEN** its last_seen updates and it is no longer dormant

#### Scenario: Unregistered agent stays dormant
- **WHEN** an agent has unregistered
- **THEN** it is dormant regardless of when it was last seen
