<!-- Bind approval to original scoped plan; planned design only, no implementation claimed. -->

# Ownership

This file owns Verified or rejected reference.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Same nickname neither identity nor authority.

# Integration

~~~text
Qualified approval and exact Book/plan revision
   ↓
Bind approval to original scoped plan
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
