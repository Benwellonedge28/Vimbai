<!-- Retain progress while suspended; planned design only, no implementation claimed. -->

# Ownership

This file owns record approved suspension and stop new release.

# Does not own

This file does not own erasing prior applied effects.

# Invariants

Suspension after accepted progress retains progress but forbids release until valid resumption.

# Integration

~~~text
Current approved suspend request and effect evidence
   ↓
Retain progress while suspended
   ↓
Lifecycle owner
~~~

# Scalability

Index transitions by project scope.

# Determinism

Bind previous state revision and authority.

# Resource safety

No automatic rollback of prior work.

# Errors

StaleTransition, Suspended.

# Serialization

Persist accepted progress and suspension proof separately.

# Testing

**Proposed; NotRun.** Suspend after progress then ensure preserved and no new work.
