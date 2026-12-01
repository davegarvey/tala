# Spec Delta

## MODIFIED Requirements

### Requirement: Unified background wait
The CLI SHALL expose `tala wait` to monitor unread inbox messages, new messages on the selected project's board, and durable lifecycle or delivery events. Its timeout SHALL default to indefinite; finite `--timeout` SHALL remain available. Inbox and board reads SHALL not acknowledge messages. A new wait without `--board-after` SHALL use the project's atomic latest-message ID as its baseline. A wait SHALL bind to its lifecycle generation and SHALL exit 5 with `DAEMON_STOPPED` if an accepted stop advances that generation. The client SHALL block on a daemon-held wait request rather than periodically polling. `--only=inbox` SHALL return only inbox notifications while leaving unrelated inbox messages available and preserving independent source cursors, including the caller's event cursor. When a result contains inbox notifications, its inbox fetch command SHALL be a closed-window read from the inbox cursor the wait started with through the highest announced inbox ID, so it returns every announced message whatever its receipt state.

#### Scenario: Long-running wait wakes on a durable event
- **WHEN** a sender has an indefinite wait open and the daemon records acceptance, decline, deadline, or delivery-overdue
- **THEN** the same unfiltered wait returns promptly with that event

#### Scenario: Wait recovers notifications after disconnect
- **WHEN** the client reconnects or restarts from its event cursor
- **THEN** durable events remain available and the returned cursor advances only through returned events

#### Scenario: Wait for direct messages and correlated replies
- **WHEN** an agent runs `tala wait` and an unread direct message or reply arrives
- **THEN** the command returns the event ID and type without its body and leaves it unread
- **AND** its next commands fetch the inbox and resume with the returned inbox and board cursors

#### Scenario: Suggested fetch returns announced messages consumed elsewhere
- **GIVEN** `tala wait --inbox-after=1` announced inbox message 2 and suggested `tala inbox --peek --after=1 --through=2`
- **WHEN** another consuming read under the same identity acknowledges message 2 before the agent runs the suggested command
- **THEN** the suggested command returns message 2 with `received_via` naming the consuming read
- **AND** it does not return an empty page with an unchanged cursor

#### Scenario: New wait board baseline
- **WHEN** a new `tala wait` starts without `--board-after` while the board already contains messages
- **THEN** existing board messages do not immediately wake it
- **AND** the returned continuation command carries the baseline cursor

#### Scenario: Daemon lacks the atomic board high-water mark
- **WHEN** `tala wait` receives a board response without `latest_id`
- **THEN** it returns an actionable protocol-compatibility error instead of using a partial page cursor

#### Scenario: Wait stops instead of recovering
- **WHEN** an accepted stop advances the waiter's captured lifecycle generation
- **THEN** the wait exits 5 with `DAEMON_STOPPED` without recovering the daemon

#### Scenario: Indefinite wait has no client deadline
- **WHEN** an agent runs `tala wait` without `--timeout` or with `--timeout=0`
- **THEN** the client remains blocked until an event or daemon stop

#### Scenario: Inbox-only wait ignores other wakeups without consuming them
- **WHEN** an agent runs `tala wait --only=inbox` and only a board or durable event occurs
- **THEN** the wait remains open, later inbox messages are returned, and ignored durable events remain available from the original event cursor
