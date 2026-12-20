<!-- Beneficial transfer; planned design only, no implementation claimed. -->

# Ownership

This file owns Beneficial transfer evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Change only authorized beneficial layer without moving registered title or disclosing unrelated holders.

# Integration

~~~text
Ownership evidence from original holder/object relationship authority
   ↓
Beneficial transfer
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

# Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

# Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

# Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

# Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

# Testing

**Proposed; NotRun.** Temporal and offline replay (NotRun). On device D, record a proposed transfer of eight units on scoped edition 9. Authority is revoked before reconnect; retain draft but do not move title. Separately, inject a lost reply after an authorized transfer commits; same original ID and intent resolves once, altered units conflict. A backdated correction produces a distinct restated view without changing the prior recorded cutoff. Additional module case: CE82-10 (NotRun): Separate 100 registered nominee units with underlying beneficial positions of 30 and 70. Expected: Keep layers distinct, outstanding 100 not 200, access permission unchanged. CE82-16 (NotRun): Serialize report containing restricted beneficial ownership data and a verified zero debt component. Expected: Export only authorized aggregates, preserving missing versus known zero.
