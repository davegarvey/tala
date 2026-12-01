## MODIFIED Requirements

### Requirement: Status output is consistent across formats
Status SHALL report selector, identity, project, and board high-water context consistently in JSON and human-readable output. When status reports a daemon error, human-readable output SHALL show the error's message and hint as well as its code.

#### Scenario: Human status shows context and availability
- **WHEN** status runs with `--format=text`
- **THEN** it labels the selector source, identity ID/name, registered project root, and board latest ID when available
- **AND** it clearly explains when identity context or the board high-water mark is unavailable

#### Scenario: Board high-water mark is read-only
- **WHEN** status reports `board_latest_id`
- **THEN** the value is the latest message ID in the registered project's board at inspection time
- **AND** reading it does not acknowledge a board message or persist a per-agent cursor

#### Scenario: Incompatible daemon shows its fix
- **WHEN** status finds a live local daemon with a different protocol version
- **THEN** JSON output reports `compatible: false`, the CLI's `protocol_version`, the daemon's `daemon_protocol_version` and `fix: "tala stop"`
- **AND** text output reports the daemon as incompatible, the protocol difference, and the instruction to run `tala stop` with the current binary
