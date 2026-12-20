<!-- Resolve exact source snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns Verified mapping or conflict.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

No remapping by account nickname.

# Integration

~~~text
Original Book and scoped snapshot reference
   ↓
Resolve exact source snapshot
   ↓
Authorized advisory and evidence review consumers
~~~

# Scalability

Bound scope and time windows; page original facts with fixed cursor coverage.

# Determinism

Pin source revision, native denomination and the effective cut.

# Resource safety

Do not elevate partial or stale observations into qualified actions.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source refs, separate proof state and version.

# Testing

**Proposed; NotRun.** Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name.
