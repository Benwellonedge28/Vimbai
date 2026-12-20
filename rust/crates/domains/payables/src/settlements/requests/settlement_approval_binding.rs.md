<!-- Settlement approval binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement approval binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Observe original independent approval reference and durable recorded version only; approval is not execution or settlement. Category: settlements / requests. Preserve the original settlement approval binding observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Settlement approval binding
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

**Proposed; NotRun.** An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision. Additional module case: SP81-06 (NotRun): Attempt supplier settlement with a live dispute hold and later authorize release for only half. Expected: No settlement on held portion; preserve hold history and exact remainder. SP81-14 (NotRun): Withdraw a plan that has no external payment and one with independently verified partial payment. Expected: Cancel only still-pending intent; observed payment remains and needs authorized correction. Keep the expected settlement approval binding observation outcome scoped to that original subject.
