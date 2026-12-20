<!-- Discount reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Discount reconciliation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Verify same exact creditor, applied receipt, qualifying original obligation and terms edition; equal total with swapped supplier does not reconcile. Category: discounts. Preserve the original discount reconciliation observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Discount reconciliation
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. Additional module case: Discount reconciliation (discounts): Resolve original outcome after lost receipt without creating another application; swapped creditor scope cannot qualify. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this discount reconciliation observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Verify same exact creditor, applied receipt, qualifying original obligation and terms edition; equal total with swapped supplier does not reconcile.
