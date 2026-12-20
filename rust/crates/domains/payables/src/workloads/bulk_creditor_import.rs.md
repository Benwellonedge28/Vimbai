<!-- Bulk creditor import; planned design only, no implementation claimed. -->

# Ownership

This file owns Bulk creditor import evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Read only original batch acceptance and covered source accounts. Equal counts with wrong creditor mapping must fail verification. Category: workloads. Preserve the original bulk creditor import observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Bulk creditor import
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

**Proposed; NotRun.** Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals. Additional module case: Bulk creditor import (workloads): A first page within 501 qualified scoped records does not qualify full coverage. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this bulk creditor import observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Read only original batch acceptance and covered source accounts. Equal counts with wrong creditor mapping must fail verification.
