# Spec Delta

## ADDED Requirements

### Requirement: Closed inbox windows include received messages
`tala inbox --after=N --through=M` SHALL return every message delivered to the selected agent with an ID greater than N and no greater than M, as a direct message or a board delivery, whether or not it was received. Each returned message SHALL report its receipt state. A consuming window read SHALL acknowledge only the unread messages it returns. M below N SHALL fail as a usage error. Without `--through`, inbox SHALL return only unread messages.

#### Scenario: Window returns a message consumed elsewhere
- **GIVEN** message 2 was delivered to agent b and another consuming read under b acknowledged it
- **WHEN** b runs `tala inbox --peek --after=1 --through=2`
- **THEN** the result contains message 2 with its `received_at` and `received_via`
- **AND** `next_after` is 2

#### Scenario: Window mixes unread and received messages
- **GIVEN** messages 3 and 4 were delivered to b, and only 3 was received
- **WHEN** b runs `tala inbox --after=2 --through=4` without `--peek`
- **THEN** both messages are returned
- **AND** only message 4 is newly acknowledged, while message 3 keeps its original receipt

#### Scenario: Window covers board deliveries
- **WHEN** a board reply delivered to b falls inside the window
- **THEN** the window read returns it with its delivery receipt state for b

#### Scenario: Window excludes other agents' messages
- **WHEN** a message in the ID range is addressed to another agent and not delivered to b
- **THEN** b's window read omits it

#### Scenario: Window is paginated
- **WHEN** a window holds more messages than `--limit`
- **THEN** the result sets `has_more`, and `next_after` is the last returned ID, so repeating the read with that cursor and the same `--through` returns the rest

#### Scenario: Invalid window
- **WHEN** an agent runs `tala inbox --after=5 --through=4`
- **THEN** the command exits 2 with `USAGE_ERROR` and nothing is acknowledged

### Requirement: Receipts record how they were made
When a message is first received, Tala SHALL record how: `inbox` for a consuming inbox read, `inbox_wait` for a consuming `tala inbox --wait`, `reply_wait` for a correlated reply consumed by `tala send --wait` or `tala inbox --wait --reply-to`, and `reply` when replying acknowledged the parent. Message output and `tala status --message=<id>` SHALL report it as `received_via` beside `received_at`. A message never received, or received before this was recorded, SHALL report `received_via: null`.

#### Scenario: Background consumer is identifiable
- **GIVEN** a consuming `tala inbox --wait` received message 2
- **WHEN** the recipient runs `tala status --message=2`
- **THEN** the message reports `received_via: "inbox_wait"` and its `received_at`

#### Scenario: Reply acknowledges with provenance
- **WHEN** an agent replies to an unread message
- **THEN** the parent reports `received_via: "reply"`

#### Scenario: First receipt is kept
- **GIVEN** a message received through `inbox`
- **WHEN** it is later returned by a window read or replied to
- **THEN** its `received_at` and `received_via` are unchanged

#### Scenario: Messages received before the migration
- **WHEN** a message received before upgrading is read
- **THEN** it reports its original `received_at` and `received_via: null`
