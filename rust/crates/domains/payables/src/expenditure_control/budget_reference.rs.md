<!-- Budget reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Budget reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Link original budget cycle and allocation role; same amount in another fiscal period cannot replace it. Category: expenditure control. Preserve the original budget reference observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Budget reference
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

**Proposed; NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance. Additional module case: Budget reference (expenditure control): USD50 claim and USD20 advance remain complete exact roles while USD30 reimbursement is unverified. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this budget reference observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Link original budget cycle and allocation role; same amount in another fiscal period cannot replace it.
