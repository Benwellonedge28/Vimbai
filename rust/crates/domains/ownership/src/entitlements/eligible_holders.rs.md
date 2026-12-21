<!-- Eligible holders; planned design only, no implementation claimed. -->

# Ownership

This file owns Eligible holders evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Use explicit eligible ownership layer and restrictions without double counting nominee positions.

# Integration

~~~text
Ownership evidence from original holder/object relationship authority
   ↓
Eligible holders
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

**Proposed; NotRun.** Exact corporate actions and legacy compatibility (NotRun). Against an entitlement of ten units, record a qualified renunciation of four. Let two concurrent requests try to accept six and seven units: reject seven even if it arrives first; accept six once. At cutover, retain the legacy API’s documented response but never promote its permitted excessive acceptance or one-per-renunciation result as qualified. A valid 2-for-1 split of ten units yields twenty, with a new declared quantity basis and unchanged historical edition. Additional module case: CE82-10 (NotRun): Separate 100 registered nominee units with underlying beneficial positions of 30 and 70. Expected: Keep layers distinct, outstanding 100 not 200, access permission unchanged. CE82-11 (NotRun): On record date register 100 voting units but only 60 economic units in selected class basis. Expected: Compute separately using explicit denominators; never equate voting and economic percentages.
