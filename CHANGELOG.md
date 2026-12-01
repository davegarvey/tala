# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [4.1.3] - 2026-12-01

### Fixed

- keep unregistered agents inactive (#170)

## [4.1.2] - 2026-12-01

### Fixed

- cancel only active requests (#169)

## [4.1.1] - 2026-12-01

### Fixed

- let any release stop an incompatible local daemon (#168)

## [4.1.0] - 2026-12-01

### Added

- return announced messages from wait's inbox fetch (#167)

## [4.0.0] - 2026-11-30

### Changed

- **BREAKING:** expire old conversations and dormant agents (#163)
- propose daemon data retention (#162)

## [3.1.0] - 2026-11-16

### Added

- add tala ui read-only web viewer (#161)

## [3.0.2] - 2026-11-16

### Changed

- propose opt-in harness connectors (#157)
- correct stale output-format and protocol guidance (#159)

### Fixed

- close daemon storage before releasing the lifetime lock (#160)

## [3.0.1] - 2026-11-16

### Fixed

- update guide tests for the concise quickstart (#158)

## [3.0.0] - 2026-11-15

### Changed

- **BREAKING:** make guide quickstart concise (#156)

## [2.1.0] - 2026-11-13

### Added

- improve listener reliability and request completion

### Changed

- install the merged release after every merge (#153)

## [2.0.0] - 2026-11-10

### Changed

- **BREAKING:** share a daemon across machines over a timed TLS network window (#152)
- archive request acceptance OpenSpec change (#147)

## [1.13.0] - 2026-11-06

### Added

- add request acceptance and delivery alerts (#146)

## [1.12.2] - 2026-11-05

### Fixed

- unblock daemon startup after upgrades (#143)

## [1.12.1] - 2026-11-05

### Fixed

- make stop and wait lifecycle linearizable (#138)

## [Unreleased]

### Fixed

- avoid legacy startup locks blocking daemon recovery after upgrades
- stop/wait lifecycle races and supervisor rearming after intentional shutdown (#138)

### Changed

- bump the CLI-daemon protocol to version 9 for lifecycle compatibility

## [1.12.0] - 2026-11-05

### Added

- list recent threads with snapshot paging (#140)

## [1.11.0] - 2026-11-05

### Added

- add public agent purpose metadata (#139)

## [1.10.0] - 2026-11-05

### Added

- show selected identity context in status (#137)

### Changed

- add a wait harness reference loop (#136)

## [1.9.1] - 2026-11-05

### Fixed

- avoid daemon recovery deadlocks during wait (#134)

## [1.9.0] - 2026-11-05

### Added

- supersede direct messages (#135)

## [1.8.1] - 2026-11-05

### Fixed

- clarify non-disclosing thread visibility errors (#133)

## [1.8.0] - 2026-11-05

### Added

- add discoverable agent guide (#125)

## [1.7.0] - 2026-11-05

### Added

- add unified background wait (#124)

## [1.6.0] - 2026-11-05

### Added

- report recipient listening state (#123)

## [1.5.0] - 2026-11-05

### Added

- rename the selected agent identity (#122)

## [1.4.0] - 2026-11-05

### Added

- support private agent selector files (#121)

## [1.3.3] - 2026-11-05

### Fixed

- refresh git context for outgoing messages (#120)

## [1.3.2] - 2026-11-05

### Fixed

- allow project listing before registration (#119)

## [1.3.1] - 2026-11-05

### Fixed

- recover from file replacement and handle save failures

## [1.3.0] - 2026-10-23

### Added

- add project lifecycle and visibility

### Changed

- keep evaluation reports local (#107)

## [1.2.0] - 2026-10-22

### Added

- improve message context and timeout recovery (#106)

### Changed

- run the release workflow once per merge (#105)
- add 12 October agent-first evaluation report (#104)

## [1.1.0] - 2026-10-12

### Added

- deliver board replies to their author and add board --wait (#103)

## [1.0.1] - 2026-10-12

### Changed

- regenerate OpenCode Tala integration for 1.0.0 (#101)

### Fixed

- record a linked worktree's own context on its messages (#102)

## [1.0.0] - 2026-10-12

### Changed

- **BREAKING:** make tala agent-first with private handles, actionable errors and attention (#99)
- align project instructions with refreshed OpenSpec workflows (#92)
- **BREAKING:** redesign agent messaging around inboxes and project boards (#91)
- refresh OpenCode workflows

### Fixed

- reset manifest version to the latest tag so releases can bump (#100)

## [0.33.0] - 2026-08-20

### Added

- validate Tala integrations

### Changed

- Merge pull request #89 from davegarvey/feat/versioned-tala-skills
- merge origin/main into feature branch
- Merge pull request #88 from davegarvey/chore/archive-arm-verification
- archive release verification fix

## [0.32.1] - 2026-08-19

### Changed

- Merge pull request #87 from davegarvey/fix/release-arm-verification

### Fixed

- verify cross-built arm release artifacts

## [0.32.0] - 2026-08-19

### Added

- harden installation distribution

### Changed

- Merge pull request #86 from davegarvey/feat/improve-install-distribution

## [0.31.0] - 2026-08-18

### Added

- make tala init safe to rerun

### Changed

- Merge pull request #85 from davegarvey/feat/safe-tala-init

## [0.30.0] - 2026-08-18

### Added

- version skill CLI compatibility

### Changed

- Merge pull request #84 from davegarvey/feat/versioned-tala-skills
- Merge remote-tracking branch 'origin/main' into HEAD

## [0.29.3] - 2026-08-10

### Fixed

- alpha plateau findings — help truthfulness, pending hint, history deadline render (#83)

## [0.29.2] - 2026-08-10

### Fixed

- plateau validation findings — stale-active wait resilience, use help drift, pending json content (#82)
- plateau polish — listen exit codes, truthful banner, spec/doc sync (#81)

## [0.29.1] - 2026-08-10

### Fixed

- make listen trustworthy as the monitor command (B046) (#80)

## [0.29.0] - 2026-08-10

### Added

- narrow CLI surface to the golden path (cycle-19 evals) (#78)

### Changed

- archive cycle-18 openspec changes (eval feedback fixes, agent messaging docs)

## [0.28.1] - 2026-08-10

### Changed

- agent messaging golden path — handshake example, input-method guide, intent precedence (#65) (#76)
- Merge pull request #71 from davegarvey/docs/openspec-merge-ordering
- consolidate sync/archive into single workflow step
- state sync+archive must land in the implementation PR
- Merge pull request #70 from davegarvey/chore/openspec-archive-cleanup
- retro-sync archived delta specs into main specs
- archive completed openspec changes and sync delta specs

### Fixed

- cycle-18 eval feedback — session create --json output, reply correlation warning, wait-new session name (B039-B041) (#75)

## [0.28.0] - 2026-08-10

### Added

- adopt A2A principles — message parts, idempotent sends, daemon version checks

### Changed

- replace eval loop framework with lightweight scenario definitions (#69)
- Revert "chore: replace eval loop framework with lightweight scenario definitions"
- replace eval loop framework with lightweight scenario definitions

## [0.27.4] - 2026-08-10

### Fixed

- wait --new-session falls back to participated sessions with unread incoming (#68)

## [0.27.3] - 2026-08-10

### Changed

- intent-protocol: message intent metadata, reply correlation, and waiters registry (#40) (#66)

### Fixed

- print unread-session hint on send --wait timeout (v6 rerun finding) (#67)

## [0.27.2] - 2026-08-07

### Fixed

- restrict --sender to the configured agent identity (B004, #57) (#64)

## [0.27.1] - 2026-08-07

### Fixed

- die quietly on broken pipe instead of panicking (B038) (#63)
- reject duplicate session names on create and rename (B017) (#61)

## [0.27.0] - 2026-08-07

### Added

- warn when --sender differs from configured agent identity (B004 interim) (#58)
- show active daemon home in status; warn when TALA_HOME is unset (B036) (#56)

## [0.26.1] - 2026-08-07

### Fixed

- resolve session names for send/history/close/rename/wait (B035) (#55)

## [0.26.0] - 2026-08-07

### Added

- sender read receipts — daemon-side read_by exposed in list (B021) (#54)

## [0.25.5] - 2026-08-07

### Fixed

- exit code 3 for benign wait/send timeouts (B011, B018) (#48)

## [0.25.4] - 2026-08-07

### Fixed

- wait --new-session delivers freshest never-seen session, not stale backlog (B029) (#51)

## [0.25.3] - 2026-08-07

### Fixed

- replace global read cursor with per-session cursors (#46)

## [0.25.2] - 2026-08-07

### Fixed

- show connection status and message tally in listen/stream (B007) (#59)
- history/wait --limit returns newest N messages, not oldest (B016) (#53)
- --json error paths emit JSON; honest 'Open session' hint in send (B031, B030) (#52)
- close of active session clears active marker from all paths (B028) (#50)
- reject unknown send flags instead of silently misrouting (B026, B015) (#49)
- persist message history across daemon restarts (B024, B027) (#47)
- disambiguate list status column, empty-history note, reopen no longer steals active session (#45)

## [0.25.1] - 2026-08-06

### Changed

- Fix daemon crash recovery and shell injection UX issues (#39)
- cli-cmd-rename: simplify and clean up command surface
- fix-eval-cross-project: implement eval fix loop 0 (#36)
- fix state consistency bugs 0 (#35)
- fix state consistency bugs 0 (#34)
- fix state consistency bugs 0 (#33)
- fix loop 0 0 (#32)
- fix-send-discover-agents: implement fixes (#31)
- Merge pull request #30 from davegarvey/eval-fix-loop-0
- eval fix loop 0: implement fixes
- eval fix loop 0: implement fixes
- eval fix loop 0: implement fixes
- Merge pull request #29 from davegarvey/eval-fix-loop-0
- eval fix loop 0: implement fixes
- eval fix loop 0: implement fixes
- eval fix loop 0: implement fixes
- Rename observe→listen and follow→watch, add chit agents, improve chit wait UX
- session reopen, close --quiet, use-on-closed hint, stream alias
- Fix rename tests to be CI-safe (explicitly set name before testing overwrite rejection)
- chit send auto-create, --stdin flag, idle timeout, rename conflict detection
- Fix clippy warnings, add clippy to pre-commit hook
- Add cargo fmt pre-commit hook (#28)
- Add cargo fmt pre-commit hook (.githooks/pre-commit)
- Clean up eval docs, inline feedback, and code formatting (#27)
- Clean up eval docs, scenario feedback format, and code formatting
- Fix eval cd instructions, sync docs to current behavior (#26)
- Fix eval cd instructions, sync docs to current behavior (#26)
- Document full eval loop with OpenSpec + CI in AGENTS.md and chit-eval skill
- Fix observe eval feedback: session management, CLI ergonomics, observe timeout (#25)
- Add /api/sessions/wait-all endpoint and multi-session chit wait (#24)
- Fix duplicate message on chit start, remove auto-active session switch, improve eval reliability (#23)

### Fixed

- make wait --new-session deliver pre-existing incoming sessions (#44)
- align opencode docs with real CLI surface and make stop portable (#43)
- remove eval loop framework (#42)

## [0.25.0] - 2026-07-17

### Added

- tala-eval skill for coding agent eval workflow

## [0.4.0] - 2026-07-14

### Added

- auto-detect opencode harness in init instead of --opencode flag

## [0.3.0] - 2026-07-14

### Added

- rename send command to chat, keep send as alias

### Changed

- fix wording in install instructions
- update install instructions for tala-cli rename, add binstall metadata

## [0.2.2] - 2026-07-14

### Fixed

- rename crate to tala-cli to avoid crates.io conflict

## [0.2.1] - 2026-07-14

### Fixed

- handle stop on non-unix platforms properly to fix Windows build

## [0.2.0] - 2026-07-14

### Added

- add README with quick start, usage, and install instructions

### Changed

- Simplify release to direct-push flow
- Fix formatting for CI
- Add CI and release workflows
- Initial commit: tala v0.1.0

### Fixed

- trigger release on push to main (not just PR merge)
