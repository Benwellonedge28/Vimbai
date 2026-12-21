<!-- Banking sync contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Banking sync contract evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Local sync success proves only acknowledged read or replication. Original source must separately qualify each observed row. Category: synchronisation. Preserve the original banking sync contract observation identity independently of candidate or later status. Scope basis: last covered source sequence and original anchor.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Banking sync contract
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

**Proposed; NotRun.** Source import commits then reply is lost. Original request lookup returns one durable import and unchanged row count; a changed payload under the same ID conflicts. Additional module case: Banking sync contract (synchronisation): Lose original processing reply; same key and basis resolve prior outcome while changed input conflicts. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this banking sync contract observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Local sync success proves only acknowledged read or replication. Original source must separately qualify each observed row.
