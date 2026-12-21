<!-- Import checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns Import checkpoint evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Persist contiguous logical row progress plus artifact digest and verified application receipts; an advanced read cursor is insufficient.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Import checkpoint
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

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. Additional module case: BT77-06 (NotRun): Ingest statement sequence 10 then 12; sequence 11 arrives after checkpoint creation. Expected: Store 12 as staged; do not assert continuity through 12 until qualifying 11 is applied. BT77-07 (NotRun): Crash after committing observations and before acknowledging their batch. Expected: Replay original batch ID; return the existing receipt and count every observation once.
