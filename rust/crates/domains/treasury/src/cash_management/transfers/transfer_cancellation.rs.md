<!-- Transfer cancellation; planned design only, no implementation claimed. -->

# Ownership

This file owns Transfer cancellation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Show a previously recorded cancellation only for a scoped request that was pending at that cut; settled history needs an independent authorized compensating movement.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Transfer cancellation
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Additional module case: BT77-09 (NotRun): Attempt two USD 60 reservations against USD 100 available and USD 10 retained minimum. Expected: At most one reservation commits; the balance cannot be promised twice. BT77-10 (NotRun): Lose reply after confirmed internal Book transfer of USD 25 from 100 to 20. Expected: Query original operation, observe 75 and 45 only on committed pair, and do not instruct a bank or apply another movement.
