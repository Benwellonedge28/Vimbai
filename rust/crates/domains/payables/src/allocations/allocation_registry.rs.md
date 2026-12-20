<!-- Allocation registry; planned design only, no implementation claimed. -->

# Ownership

This file owns Allocation registry evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Lookup original applied occurrence after response loss at exact committed edition, never treat record registered as confirmed payment. Category: allocations. Preserve the original allocation registry observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Allocation registry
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. Additional module case: SP81-02 (NotRun): Apply the USD 30 receipt and lose the response after committed application. Expected: Original operation returns same receipt and outstanding 70; no duplicate reduction. SP81-03 (NotRun): Submit parallel USD 30 allocations against one USD 50 receipt. Expected: Admit at most one; 20 remain; never consume receipt twice. Keep the expected allocation registry observation outcome scoped to that original subject.
