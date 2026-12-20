<!-- Settlement evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement evidence evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Qualified original external evidence is not local approval or accounting receipt. Category: settlements / confirmation. Preserve the original settlement evidence observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Settlement evidence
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. Additional module case: SP81-07 (NotRun): Observe provider gross USD 100, fee USD 3 and independent bank net USD 97. Expected: Reconcile exact legs while keeping observed, applied and posted states separate. SP81-15 (NotRun): Use an approved USD 5 discount and USD 10 withholding against USD 100 with USD 85 confirmed cash. Expected: Track 85 cash, 5 discount and 10 withholding separately; only authorized applications close residual. Keep the expected settlement evidence observation outcome scoped to that original subject.
