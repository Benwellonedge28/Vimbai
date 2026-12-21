<!-- Settlement reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement reconciliation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Exact source association and recognized same-currency allocation required; equal totals with swapped creditors fail. Category: settlements / reconciliation. Preserve the original settlement reconciliation observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Settlement reconciliation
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. Additional module case: SP81-07 (NotRun): Observe provider gross USD 100, fee USD 3 and independent bank net USD 97. Expected: Reconcile exact legs while keeping observed, applied and posted states separate. SP81-15 (NotRun): Use an approved USD 5 discount and USD 10 withholding against USD 100 with USD 85 confirmed cash. Expected: Track 85 cash, 5 discount and 10 withholding separately; only authorized applications close residual. Keep the expected settlement reconciliation observation outcome scoped to that original subject.
