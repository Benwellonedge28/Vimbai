<!-- Settlement reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Reference actual provider-confirmed occurrence and independently applied proof separately. Category: settlements. Preserve the original settlement reference observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Settlement reference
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. Additional module case: SP81-12 (NotRun): Restore identical totals but swap two debtor or creditor identifiers. Expected: Reject activation and report association mismatch; original history remains readable. SP81-13 (NotRun): Receive conflicting propositions for the same confirmed provider key with different amounts. Expected: Preserve both; no second verified amount or financial apply. Keep the expected settlement reference observation outcome scoped to that original subject.
