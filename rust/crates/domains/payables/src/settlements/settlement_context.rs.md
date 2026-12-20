<!-- Settlement context; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement context evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Original scoped obligation, currency and receipt roles pinned at version before qualified read. Category: settlements. Preserve the original settlement context observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Settlement context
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. Additional module case: SP81-04 (NotRun): Attempt to allocate USD 30 evidence to EUR 30 payable without conversion proof. Expected: Reject mismatch; retain both native positions unchanged. SP81-06 (NotRun): Attempt supplier settlement with a live dispute hold and later authorize release for only half. Expected: No settlement on held portion; preserve hold history and exact remainder. Keep the expected settlement context observation outcome scoped to that original subject.
