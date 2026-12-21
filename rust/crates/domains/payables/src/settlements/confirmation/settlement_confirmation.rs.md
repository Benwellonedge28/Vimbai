<!-- Settlement confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement confirmation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Read original independent confirmation authenticity and scoped payment amounts separately from Payables application. Category: settlements / confirmation. Preserve the original settlement confirmation observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Settlement confirmation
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. Additional module case: SP81-02 (NotRun): Apply the USD 30 receipt and lose the response after committed application. Expected: Original operation returns same receipt and outstanding 70; no duplicate reduction. SP81-07 (NotRun): Observe provider gross USD 100, fee USD 3 and independent bank net USD 97. Expected: Reconcile exact legs while keeping observed, applied and posted states separate. Keep the expected settlement confirmation observation outcome scoped to that original subject.
