<!-- Accounting receipt binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Accounting receipt binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Require original amount and creditor matching independent Accounting receipt separately from observed settlement. Category: settlements / reconciliation. Preserve the original accounting receipt binding observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Accounting receipt binding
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. Additional module case: SP81-08 (NotRun): Ingest a terminal sync acknowledgement with no funding, stock or posting receipt. Expected: Show synced only, never settled, stock-applied or posted. SP81-16 (NotRun): Report matched amounts while one mandatory evidence anchor is missing and another recorded value is zero. Expected: Report partial coverage and distinguish missing from verified zero. Keep the expected accounting receipt binding observation outcome scoped to that original subject.
