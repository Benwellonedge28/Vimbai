<!-- Matching reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Matching reconciliation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Keep exact exception member links and prepared evidence, not aggregate fit alone. Category: matching / exceptions. Preserve the original matching reconciliation observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Matching reconciliation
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. Additional module case: SP81-05 (NotRun): Receive ten ordered units at USD 2 each but only seven pass inspection. Expected: Qualify up to USD 14 on admitted lines; leave USD 6 discrepancy explicit. SP81-12 (NotRun): Restore identical totals but swap two debtor or creditor identifiers. Expected: Reject activation and report association mismatch; original history remains readable. Keep the expected matching reconciliation observation outcome scoped to that original subject.
