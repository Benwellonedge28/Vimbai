<!-- Feed watermark; planned design only, no implementation claimed. -->

# Ownership

This file owns Feed watermark read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Advance qualified coverage only over committed, contiguous pages; a high timestamp is not a completeness proof.

# Integration

~~~text
Original authorized scoped bank observations and review metadata
   ↓
Feed watermark
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. Additional module case: BT77-06 (NotRun): Ingest statement sequence 10 then 12; sequence 11 arrives after checkpoint creation. Expected: Store 12 as staged; do not assert continuity through 12 until qualifying 11 is applied. BT77-07 (NotRun): Crash after committing observations and before acknowledging their batch. Expected: Replay original batch ID; return the existing receipt and count every observation once.
