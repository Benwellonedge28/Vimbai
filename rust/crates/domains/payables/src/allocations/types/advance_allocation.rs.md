<!-- Advance allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns Advance allocation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Retain USD20 qualified advance original, reason and previously observed expense relationship independently of USD50 claim and unconfirmed reimbursement. Category: allocations / types. Preserve the original advance allocation observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Advance allocation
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

**Proposed; NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance. Additional module case: SP81-15 (NotRun): Use an approved USD 5 discount and USD 10 withholding against USD 100 with USD 85 confirmed cash. Expected: Track 85 cash, 5 discount and 10 withholding separately; only authorized applications close residual. Keep the expected advance allocation observation outcome scoped to that original subject.
