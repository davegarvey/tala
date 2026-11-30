# Spec Delta

## MODIFIED Requirements

### Requirement: Project lifecycle preserves history
Closing or staleness SHALL NOT delete or hide project history, messages, agent identities, direct threads or board posts from explicit history and search operations. Only an explicit, confirmed purge of a closed project SHALL delete them, as defined by data retention.

#### Scenario: Read history for a closed project
- **WHEN** an agent explicitly opens an existing thread or searches messages associated with a closed project
- **THEN** Tala returns the history subject to the existing visibility rules

#### Scenario: Purged history is gone
- **WHEN** a closed project has been purged with confirmation
- **THEN** its deleted threads and board posts no longer appear in history or search, while cross-project threads it kept still do
