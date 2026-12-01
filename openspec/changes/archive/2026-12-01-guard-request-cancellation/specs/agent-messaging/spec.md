## ADDED Requirements

### Requirement: Senders cancel only active requests
A sender SHALL be able to cancel their own request only while it is active: unanswered, uncancelled, not declined and not superseded. Cancelling an already-cancelled request SHALL be idempotent and SHALL NOT create another event. Cancellation SHALL NOT change a declined, answered or superseded request. The result SHALL report whether the cancellation changed the request.

#### Scenario: Cancel an active request
- **WHEN** the sender cancels a pending or accepted request
- **THEN** the request is cancelled and the result reports `changed: true`
- **AND** a recipient who accepted it can observe one cancellation event

#### Scenario: Repeat a cancellation
- **WHEN** the sender cancels a request that is already cancelled
- **THEN** the command succeeds, reports `changed: false` and records no further event

#### Scenario: Cancel a declined request
- **WHEN** the sender cancels a request its recipient declined
- **THEN** the command fails with `INVALID_OPERATION` and the request remains declined

#### Scenario: Cancel a superseded request
- **WHEN** the sender cancels a request that a later message superseded
- **THEN** the command fails with `INVALID_OPERATION` and names the superseding message
