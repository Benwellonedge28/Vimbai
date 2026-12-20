<!-- Allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns Allocation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Ensure constituent identity, exact quantity, basis and separate posting states; sum check alone does not establish valid allocation. Category: model. Preserve the original allocation observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Allocation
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

**Proposed; NotRun.** A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct. Additional module case: Allocation (model): One authorized USD100 liability keeps identical original creditor and key on replay, never duplicating the obligation. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this allocation observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Ensure constituent identity, exact quantity, basis and separate posting states; sum check alone does not establish valid allocation.
