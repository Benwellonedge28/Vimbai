<!-- Counterparty classification; planned design only, no implementation claimed. -->

# Ownership

This file owns Counterparty classification evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Retain source role and effective classification basis, with unknown and conflicting classifications explicitly distinct. Category: classification. Preserve the original counterparty classification observation identity independently of candidate or later status. Scope basis: source-defined transaction code and qualified edition.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Counterparty classification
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

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. Additional module case: Counterparty classification (classification): Replay equivalent USD20 rows with two distinct provider IDs; preserve both. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this counterparty classification observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Retain source role and effective classification basis, with unknown and conflicting classifications explicitly distinct.
