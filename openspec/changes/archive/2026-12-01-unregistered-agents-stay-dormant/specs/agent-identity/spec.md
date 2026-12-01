## MODIFIED Requirements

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
