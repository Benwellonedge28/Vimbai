<!-- Cross organisation reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Cross organisation reconciliation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Require coherent original members and independent applied receipts before calling resolved; mismatch persists despite equal total. Category: synchronisation. Preserve the original cross organisation reconciliation observation identity independently of candidate or later status. Scope basis: last covered source sequence and original anchor.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Cross organisation reconciliation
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

**Proposed; NotRun.** Source import commits then reply is lost. Original request lookup returns one durable import and unchanged row count; a changed payload under the same ID conflicts. Additional module case: Cross organisation reconciliation (synchronisation): Lose original processing reply; same key and basis resolve prior outcome while changed input conflicts. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this cross organisation reconciliation observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Require coherent original members and independent applied receipts before calling resolved; mismatch persists despite equal total.
