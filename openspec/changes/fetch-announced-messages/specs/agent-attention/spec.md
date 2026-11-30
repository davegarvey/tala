# Spec Delta

## MODIFIED Requirements

### Requirement: Background wait notifications do not acknowledge
`tala wait` SHALL monitor unread inbox messages using a non-consuming read, including direct replies and board replies delivered to the agent. It SHALL advance its inbox notification cursor only through events returned to the caller and SHALL leave inbox receipt state unchanged. Continuation commands SHALL carry separate inbox and board cursors; replaying an older inbox cursor MAY repeat an event but SHALL NOT hide it or mark it received. Wait SHALL also return durable request lifecycle and delivery-overdue events using an identity-bound event cursor. Retention MAY delete events older than 30 days and messages in expired threads; a cursor that precedes deleted events SHALL continue from the retained events after it.

#### Scenario: Wait preserves unread receipts while returning request events
- **WHEN** an acceptance, decline, deadline, supersession or delivery-overdue event occurs while the sender is waiting
- **THEN** the blocking wait wakes with the event and leaves unrelated inbox receipts unchanged

#### Scenario: Resume after restart
- **WHEN** a wait resumes from an earlier event cursor after daemon restart
- **THEN** every unreturned durable event that retention has not expired remains available in cursor order

#### Scenario: Replaying an older event cursor
- **WHEN** a caller repeats a wait using an older event cursor
- **THEN** events may repeat but none are lost or acknowledged by replay

#### Scenario: Wait notification preserves unread receipt
- **WHEN** `tala wait` returns an unread message notification and no other read consumes it
- **THEN** `tala inbox --peek` still returns that message as unread

#### Scenario: Announced message consumed by another reader
- **WHEN** `tala wait` returns a notification and another consuming read under the same identity then acknowledges that message
- **THEN** the wait's suggested inbox fetch still returns the message, reporting that it was received and how

#### Scenario: Lost wait output can safely replay
- **WHEN** an agent resumes with an earlier inbox cursor after losing a wait result
- **THEN** the notification may repeat
- **AND** the message remains available until explicitly consumed or its thread expires

