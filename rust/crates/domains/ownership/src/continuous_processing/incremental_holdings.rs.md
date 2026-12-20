<!-- Apply original scope fact to projection only; planned design only, no implementation claimed. -->

# Ownership

This file owns Stable incremental view.

# Does not own

This file does not own Payment execution, title mutation, Book grants or financial posting.

# Invariants

Restore or stale grant cannot move title or emit a new act.

# Integration

~~~text
Verified delta and prior projection cut
   ↓
Apply original scope fact to projection only
   ↓
Authorized scope and register review
~~~

# Scalability

Page scoped holders, classes or facts at a common source cut.

# Determinism

Pin quantity basis, scope and effective/evidence edition.

# Resource safety

No implicit effects or disclosure from admission of a projection.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **Temporal and offline replay (NotRun).** On device D, record a proposed transfer of eight units on scoped edition 9. Authority is revoked before reconnect; retain draft but do not move title. Separately, inject a lost reply after an authorized transfer commits; same original ID and intent resolves once, altered units conflict. A backdated correction produces a distinct restated view without changing the prior recorded cutoff.
