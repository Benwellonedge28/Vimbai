<!-- Keep effective and recorded control snapshots; planned design only, no implementation claimed. -->

# Ownership

This file owns Historical and restated views separately.

# Does not own

This file does not own Payment execution, title mutation, Book grants or financial posting.

# Invariants

Backdated correction may not overwrite original recorded cutoff.

# Integration

~~~text
Confirmed scoped evidence and linked correction
   ↓
Keep effective and recorded control snapshots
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
