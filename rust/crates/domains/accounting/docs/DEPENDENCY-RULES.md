# Dependency Rules

## Normative responsibility

Maintain an acyclic dependency graph with accounting independent of concrete consumers.

## Integration and behavior

Use existing neutral contracts or composition-root injection; do not create duplicate shared abstractions.

## Acceptance criteria

Check Cargo dependency graph and semantic duplication during CI.

## Implementation status

Proposed design; repository-wide interface verification and implementation remain pending.
