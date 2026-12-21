<!-- Exception approval; planned design only, no implementation claimed. -->

# Ownership

This file owns Exception approval evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record exact reviewed historical exception evidence; R1 cannot apply to changed R2 or initiate settlement. Category: matching / exceptions. Preserve the original exception approval observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Exception approval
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

**Proposed; NotRun.** An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision. Additional module case: SP81-05 (NotRun): Receive ten ordered units at USD 2 each but only seven pass inspection. Expected: Qualify up to USD 14 on admitted lines; leave USD 6 discrepancy explicit. SP81-06 (NotRun): Attempt supplier settlement with a live dispute hold and later authorize release for only half. Expected: No settlement on held portion; preserve hold history and exact remainder. Keep the expected exception approval observation outcome scoped to that original subject.
