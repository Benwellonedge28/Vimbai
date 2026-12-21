<!-- Settlement cancellation; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement cancellation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Read cancellation for original request separately from independent provider outcomes; never submit cancellation or movement. Category: settlements / requests. Preserve the original settlement cancellation observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Settlement cancellation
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

**Proposed; NotRun.** An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision. Additional module case: SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt. SP81-14 (NotRun): Withdraw a plan that has no external payment and one with independently verified partial payment. Expected: Cancel only still-pending intent; observed payment remains and needs authorized correction. Keep the expected settlement cancellation observation outcome scoped to that original subject.
