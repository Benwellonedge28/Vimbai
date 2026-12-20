<!-- Format detection; planned design only, no implementation claimed. -->

# Ownership

This file owns Format detection evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Detection produces candidate schema and confidence only; conflicting matches require explicit version selection before committing rows.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Format detection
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

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. Additional module case: BT77-16 (NotRun): Migrate two accounts with matching totals but swapped external account links; interrupt migration and resume. Expected: Reject activation until owner and external identities match. Resume from the original checkpoint with no duplicated rows or effects.
