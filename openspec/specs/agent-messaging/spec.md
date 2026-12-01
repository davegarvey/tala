## Purpose

Defines agent messaging for reliable local collaboration between distinct coding agents in shared and separate projects.

## Requirements

### Requirement: Private handles are excluded from message text
The system SHALL reject message text containing a token in the generated private-handle format before storing or delivering it, without including the token in the error, and SHALL direct the sender to use a public agent ID for addressing.

#### Scenario: Private handle in direct message
- **WHEN** an agent sends a direct message or reply whose text contains a private handle
- **THEN** Tala rejects the operation before persistence and returns an error that does not echo the handle and explains that `agt_` IDs are public addresses

#### Scenario: Private handle in board post
- **WHEN** an agent posts or replies to the board with text containing a private handle
- **THEN** Tala rejects the operation before persistence and delivery with the same non-disclosing guidance

#### Scenario: Public ID and ordinary text remain valid
- **WHEN** message text contains a public `agt_` ID or ordinary text without a private handle
- **THEN** Tala processes the message normally

### Requirement: Addressed durable messages
The system SHALL require a known recipient for direct sends, attach sender context, return a globally unique message ID and thread ID, and distinguish stored, received, answered and cancelled states. Unknown recipients SHALL fail before storage. Outgoing messages SHALL identify the canonical working directory and Git worktree, branch and revision from which the command was issued when available. Changing directories SHALL NOT change the selected identity or project-board membership.

#### Scenario: Offline delivery
- **WHEN** a registered inactive recipient is sent a message
- **THEN** the message is stored and later retrievable by that same agent ID

#### Scenario: Current working directory is visible
- **WHEN** an agent registered in one checkout changes to another working directory and sends a message
- **THEN** the message retains the agent's registered project context and records the canonical directory used for that command
- **AND** the message's Git worktree, branch and revision reflect the invocation directory when it is in a Git worktree
- **AND** the selected agent identity and project-board membership remain unchanged

#### Scenario: Git context is absent outside a worktree
- **WHEN** an agent registered in a Git checkout sends a message from a directory outside any Git worktree
- **THEN** the message retains the registered project context and records no worktree, branch or revision

### Requirement: Replies and obligations
The system SHALL route reply automatically to the original sender within its thread and permit replies only by the addressed recipient. Requests SHALL remain pending after receipt until explicitly replied to, completed by their recipient with a linked answer, cancelled by their sender, or superseded by a later direct message from that sender to the same recipient in the same thread. A follow-up request SHALL not settle another request. A recipient SHALL NOT reply to a superseded request; the error SHALL identify the superseding message. An explicit acceptance SHALL record a commitment separately from reply, and reply SHALL complete the request whether or not it was accepted. A recipient MAY complete an active request by linking a newer ordinary direct message sent to the request sender; the answer may be in another thread.

#### Scenario: Delivery does not imply acceptance
- **WHEN** a recipient fetches a request without accepting it
- **THEN** it remains pending and unaccepted

#### Scenario: Reply completes an unaccepted request
- **WHEN** the addressed recipient replies before accepting
- **THEN** the request is answered and no acceptance deadline alert is emitted afterward

#### Scenario: Recipient links a separately sent answer
- **WHEN** the addressed recipient completes an active request with a newer ordinary direct message addressed to the request sender
- **THEN** the request records that message as its answer and is no longer pending
- **AND** the answer remains in its original thread and completion is visible in durable history

#### Scenario: Invalid linked answer is rejected
- **WHEN** the linked message is not an ordinary direct message from the addressed recipient to the request sender, or its ID is not newer than the request
- **THEN** completion fails without changing either message

#### Scenario: One answer completes multiple requests
- **WHEN** the recipient links one valid answer to multiple requests from the same sender
- **THEN** each request is completed and retains the shared answer reference

#### Scenario: Accepted request is superseded
- **WHEN** a sender supersedes a request after the recipient accepted it
- **THEN** the old request is no longer pending and the sender receives a durable superseded event

#### Scenario: Receipt is not an answer
- **WHEN** a recipient consumes a request
- **THEN** delivery becomes received but the request remains pending

#### Scenario: Superseding a request clears its obligation
- **WHEN** a sender posts a direct message that supersedes its unanswered request to the same recipient in the same thread
- **THEN** the older request is no longer pending
- **AND** both messages remain visible in the thread with their relationship

#### Scenario: Reply to superseded request is rejected
- **WHEN** a recipient replies to a superseded request
- **THEN** Tala returns an actionable error naming the successor message ID
- **AND** no reply message is stored

### Requirement: Inbox isolation and acknowledgment
The system SHALL return only the selected agent inbox. Consumption SHALL atomically acknowledge only returned messages; peek SHALL not acknowledge. Pages SHALL expose next_after and has_more.

#### Scenario: Concurrent consumption
- **WHEN** two commands consume one agent inbox simultaneously
- **THEN** each unread message is consumed at most once and other agent inboxes are unchanged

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

### Requirement: Direct-message recipient listening observation
Direct send and direct reply results SHALL include `recipient_presence.listening`, a boolean captured from the resolved recipient's active listening lease when Tala accepts the message. This is a point-in-time observation and SHALL NOT imply that the recipient will respond. Matching idempotent retries SHALL return the original observation. Board posts and board replies SHALL omit this field.

#### Scenario: Recipient is listening
- **WHEN** a direct message is accepted while its active recipient has a current listening lease
- **THEN** the result includes `recipient_presence.listening: true`

#### Scenario: Recipient is not listening
- **WHEN** a direct message is accepted while its recipient is inactive or has no current listening lease
- **THEN** the result includes `recipient_presence.listening: false` and the message remains queued for later retrieval

#### Scenario: Direct reply observes original sender
- **WHEN** a direct reply is accepted
- **THEN** its presence observation describes the original sender, who is the reply recipient

#### Scenario: Idempotent retry preserves observation
- **WHEN** an identical direct send or reply is retried after the recipient's listening state changes
- **THEN** the result returns the original message and original `recipient_presence.listening` value

#### Scenario: Board activity has no recipient presence
- **WHEN** a board post or board reply is accepted
- **THEN** the result omits `recipient_presence`

### Requirement: Handoff and blocking reply
The system SHALL send a handoff summary referencing a visible thread to an explicit recipient. Blocking send SHALL wait only for a correlated reply, retry transient transport failures until its deadline, return stored request details on timeout, and preserve eventual late replies. If the wait fails permanently after storage, it SHALL report the stored message ID and a command to resume waiting.

#### Scenario: Late reply
- **WHEN** send --wait times out before its recipient replies
- **THEN** exit is 3 with the stored request and the late reply remains in the sender inbox

#### Scenario: Interrupted wait recovers
- **WHEN** the daemon connection drops for two seconds during send --wait and the reply arrives afterwards
- **THEN** the wait returns the reply with exit 0

#### Scenario: Wait fails after storage
- **WHEN** the daemon stays unreachable for the rest of send --wait's deadline after storing the request
- **THEN** exit is 4, `stored` holds the request ID and `next` is a command that waits for its reply without resending

### Requirement: Non-disclosing thread visibility errors
Operations that reference a thread outside the selected identity's visible scope SHALL return `THREAD_NOT_VISIBLE`. This failure SHALL use the same public message and hint for inaccessible, missing, and malformed thread IDs, SHALL NOT reveal handles or foreign project metadata, and SHALL set `next` to `tala guide identity`.

#### Scenario: History references an inaccessible thread
- **WHEN** an agent requests history for a missing, malformed, or out-of-scope thread ID
- **THEN** Tala returns the generic `THREAD_NOT_VISIBLE` failure with identical public fields for both cases

#### Scenario: Handoff references an inaccessible thread
- **WHEN** an agent hands off a thread outside its visible scope
- **THEN** Tala returns the same non-disclosing `THREAD_NOT_VISIBLE` failure as history

#### Scenario: Another thread operation references an inaccessible thread
- **WHEN** an agent tries to continue, inspect, or reply within a thread outside its visible scope
- **THEN** Tala returns the same non-disclosing `THREAD_NOT_VISIBLE` failure

### Requirement: Direct-message amendment relationships
The system SHALL allow a direct message to supersede one earlier direct message only when both messages have the same sender, resolved recipient, and thread. The earlier message and its read/answer state SHALL be preserved. A message SHALL have at most one successor, while a successor MAY itself be superseded to form a linear chain. Board messages and direct handoffs SHALL NOT be superseded. Message output SHALL expose `supersedes` on a successor and `superseded_by` on its predecessor.

Supersession SHALL update message metadata and request obligations without interrupting work already underway. Agents SHOULD check for newer instructions at work-increment boundaries. An unread superseded message SHALL remain unread and visible with its successor relationship.

#### Scenario: A direct message supersedes an earlier message
- **WHEN** a sender sends a direct message with `--supersedes=<id>` to the same recipient in the same thread
- **THEN** the new message identifies the earlier message in `supersedes`
- **AND** the earlier message identifies the new message in `superseded_by`
- **AND** neither message's receipt or answer timestamps are changed by the relationship

#### Scenario: Thread is inferred from superseded message
- **WHEN** the sender omits `--thread` while superseding a message
- **THEN** Tala places the new message in the earlier message's thread

#### Scenario: Supersession chain is linear
- **WHEN** a sender supersedes the current latest message in a chain
- **THEN** the new message extends that chain
- **AND** an earlier message that already has a successor cannot receive a second successor

#### Scenario: Supersession cannot preempt in-flight work
- **WHEN** a direct message supersedes an instruction that its recipient is already acting on
- **THEN** Tala records the relationship and updates request obligations without interrupting the recipient's current work
- **AND** agents can check for the newer instruction at a work-increment boundary

#### Scenario: Supersession target is outside the allowed direct thread
- **WHEN** a sender targets a board post, a handoff, another sender's message, a message to another recipient, or a message in another thread
- **THEN** Tala rejects the send without storing a message

#### Scenario: Supersession target is not earlier or does not exist
- **WHEN** a sender targets an unknown, self, or future message ID
- **THEN** Tala rejects the send without storing a message

### Requirement: Supersession retries are durable and idempotent
The system SHALL include a supersession target in message canonicalization and explicit-key conflict detection. Derived retry keys SHALL distinguish sends with different supersession targets. When no supersession target is supplied, retry identity SHALL remain compatible with existing sends.

#### Scenario: Matching superseding retry
- **WHEN** an identical superseding send is retried with the same sender and idempotency key
- **THEN** Tala returns the original message and its original amendment relationship without creating another successor

#### Scenario: Changed supersession target conflicts
- **WHEN** a retry reuses an explicit idempotency key with a different supersession target
- **THEN** Tala returns `IDEMPOTENCY_CONFLICT` and stores no message

#### Scenario: Existing ordinary-send retry remains compatible
- **WHEN** an ordinary send without `--supersedes` is retried after upgrading storage
- **THEN** the send retains its existing explicit and derived idempotency behavior

### Requirement: Thread-list visibility follows participation and grants
The thread list SHALL include direct threads visible through conversational participation or a direct handoff grant. It SHALL include board threads only when the identity authored a board post or reply.

#### Scenario: Direct conversational participant
- **WHEN** an identity sent or received a non-handoff message in a direct thread
- **THEN** the thread appears with its conversational participants

#### Scenario: Direct handoff-only recipient
- **WHEN** an identity has only received a direct handoff grant for a thread
- **THEN** the thread appears and handoff-only recipients are listed separately from conversational participants

#### Scenario: Board author or replier
- **WHEN** an identity authored a post or reply in a board thread
- **THEN** that thread appears in its list

#### Scenario: Same-project board bystander
- **WHEN** an identity can browse a board through project context but did not author a post or reply in a thread
- **THEN** that thread is absent from its history list

#### Scenario: Identity without visible threads
- **WHEN** an identity has no conversational participation or direct handoff grants
- **THEN** the history list is empty

### Requirement: Thread-list attention is canonical and non-consuming
Thread summaries SHALL count unread messages and pending requests using Tala's canonical delivery and request rules without acknowledging or changing any delivery receipt.

#### Scenario: Direct and board unread counts
- **WHEN** an identity has unreceived direct messages, including handoffs, or unreceived board deliveries for a thread
- **THEN** the thread unread count includes those deliveries

#### Scenario: Fresh and stale requests
- **WHEN** an identity has unanswered, uncancelled, nonsuperseded requests in a thread
- **THEN** fresh and stale counts match `tala pending` and `tala pending --stale`, including the existing 24-hour and inactive-counterpart rules

#### Scenario: Listing does not acknowledge deliveries
- **WHEN** an identity lists threads with unread messages or board deliveries
- **THEN** receipt state remains unchanged and inbox or board reads still return those deliveries as unread

### Requirement: Request acceptance decisions
The addressed recipient SHALL be able to accept or decline an active request. Repeating the same decision SHALL be idempotent and SHALL NOT create another event; conflicting decisions SHALL fail. Decisions SHALL NOT reopen answered, cancelled, or superseded requests.

#### Scenario: Accept a request once
- **WHEN** the recipient accepts an active request
- **THEN** the request records acceptance and its sender can observe one acceptance event

#### Scenario: Decline a request once
- **WHEN** the recipient declines an active request with an optional reason
- **THEN** the request records decline and its sender can observe one decline event

#### Scenario: Sender or other agent attempts a decision
- **WHEN** an agent other than the addressed recipient accepts or declines
- **THEN** the operation fails without changing request state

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

### Requirement: Acceptance deadlines
Senders MAY set an acceptance deadline when creating a request. Expiry SHALL alert the sender without marking the request failed, cancelling it, or preventing later acceptance. Answering, cancellation, or supersession before expiry SHALL suppress the expiry alert.

#### Scenario: Deadline expires without acceptance
- **WHEN** an active request with an opt-in deadline remains unaccepted past its deadline
- **THEN** one durable deadline event becomes visible and the request remains open

#### Scenario: Request settles before its deadline
- **WHEN** a request is answered, cancelled, or superseded before expiry
- **THEN** no deadline event is created

#### Scenario: Late acceptance after expiry
- **WHEN** the recipient accepts after the sender was alerted about expiry
- **THEN** acceptance succeeds and is visible as a separate event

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

#### Scenario: Window cannot wait
- **WHEN** an agent runs `tala inbox --wait --through=4`
- **THEN** the command exits 2 with `USAGE_ERROR`, because a window includes received messages and `tala wait` is the listening command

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
