<!-- Interest reduction; planned design only, no implementation claimed. -->

# Ownership

This file owns Interest reduction evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Bind verified rate change to affected intervals, with posted periods requiring independent correction.

# Integration

~~~text
Original obligation, terms, Accounting or independently observed evidence
   ↓
Interest reduction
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

**Proposed; NotRun.** Lease change and independent evidence (NotRun). An accepted lease has USD1,000 recognized carrying amount, and an independently approved partial termination measures USD300 attributable to termination. Keep original edition and show proposed USD700 retained under the fixture basis. Asset update, liability measurement and committed financial effects are independent outcomes: one receipt cannot approve all. Missing valuation input blocks qualified new measurement, not retrieval of prior one. Additional module case: CE82-03 (NotRun): Allocate USD 100 confirmed repayment under terms allocating 10 fee, 20 interest and 70 principal. Expected: Record 30 combined charges and exactly 70 principal reduction under distinct legs. CE82-14 (NotRun): Approve new terms after an earlier cash and ledger cut, then replay the prior authorized snapshot. Expected: Return old exact terms and evidence; new version applies only at authorized effective dates.
