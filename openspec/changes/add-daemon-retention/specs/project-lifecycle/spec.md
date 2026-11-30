# Spec Delta

## MODIFIED Requirements

### Requirement: Project lifecycle preserves history
Closing or staleness SHALL NOT delete or hide project history, messages, agent identities, direct threads or board posts from explicit history and search operations. Data retention MAY delete them, and the project record, according to its windows, whether the project is open or closed.

#### Scenario: Read history for a closed project
- **WHEN** an agent explicitly opens an existing thread or searches messages associated with a closed project
- **THEN** Tala returns the retained history subject to the existing visibility rules

#### Scenario: Closing does not shorten retention
- **WHEN** an owner closes a project
- **THEN** its threads expire on the same windows as those of an open project
