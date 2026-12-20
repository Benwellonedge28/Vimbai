<!-- Ingestion pipeline; planned design only, no implementation claimed. -->

# Ownership

This file owns Ingestion pipeline evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record original scoped input receipt and covered rows; transport response does not prove a complete accepted import. Category: bank feed / ingestion. Preserve the original ingestion pipeline observation identity independently of candidate or later status. Scope basis: original provider statement and observation ID.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Ingestion pipeline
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

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. Additional module case: Ingestion pipeline (bank feed / ingestion): Replay equivalent USD20 rows with two distinct provider IDs; preserve both. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this ingestion pipeline observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Record original scoped input receipt and covered rows; transport response does not prove a complete accepted import.
