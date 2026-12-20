<!-- Duplicate settlement guard; planned design only, no implementation claimed. -->

# Ownership

This file owns Duplicate settlement guard evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Do not double-represent the exact receipt ID after lost reply. Different equal-value scoped records stay separate. Category: settlements / reconciliation. Preserve the original duplicate settlement guard observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Duplicate settlement guard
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. Additional module case: SP81-02 (NotRun): Apply the USD 30 receipt and lose the response after committed application. Expected: Original operation returns same receipt and outstanding 70; no duplicate reduction. SP81-13 (NotRun): Receive conflicting propositions for the same confirmed provider key with different amounts. Expected: Preserve both; no second verified amount or financial apply. Keep the expected duplicate settlement guard observation outcome scoped to that original subject.
