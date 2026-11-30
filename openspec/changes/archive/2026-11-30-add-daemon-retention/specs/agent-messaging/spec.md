# Spec Delta

## MODIFIED Requirements

### Requirement: Retry and restart durability
Every send SHALL include an idempotency key scoped to sender; without an explicit key it SHALL derive from sender, routing and content. Derived keys SHALL deduplicate identical sends within 10 minutes; explicit keys SHALL deduplicate for as long as the original message is retained. Matching retries SHALL return the original message marked duplicate; changed routing, metadata or content under one explicit key SHALL fail as conflict. Durable deduplication SHALL survive restart.

#### Scenario: Key conflict
- **WHEN** one explicit key is reused with another recipient
- **THEN** the second operation fails without another message

#### Scenario: Blind resend
- **WHEN** an agent repeats an identical send without a key two minutes after the first
- **THEN** the result returns the original message ID with duplicate true and no new message is stored

#### Scenario: Deliberate repeat later
- **WHEN** an agent sends identical text without a key after the deduplication window
- **THEN** a new message is stored

#### Scenario: Same text from different agents
- **WHEN** two agents in one checkout send identical text to the same recipient without keys
- **THEN** two messages are stored
