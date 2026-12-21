<!-- Consent reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Consent reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Retain exact party and material digest consent, validating effective authority before commitment.

# Integration

~~~text
Ownership evidence from original holder/object relationship authority
   ↓
Consent reference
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

**Proposed; NotRun.** Temporal and offline replay (NotRun). On device D, record a proposed transfer of eight units on scoped edition 9. Authority is revoked before reconnect; retain draft but do not move title. Separately, inject a lost reply after an authorized transfer commits; same original ID and intent resolves once, altered units conflict. A backdated correction produces a distinct restated view without changing the prior recorded cutoff. Additional module case: CE82-09 (NotRun): Transfer 30 units from a 100-unit position subject to a separate 80-unit lock. Expected: Reject request; actual holding unchanged and no re-authorized Book access. CE82-14 (NotRun): Approve new terms after an earlier cash and ledger cut, then replay the prior authorized snapshot. Expected: Return old exact terms and evidence; new version applies only at authorized effective dates.
