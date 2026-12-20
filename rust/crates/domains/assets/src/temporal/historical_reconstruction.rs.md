<!-- Replay original history with exact relationships; planned design only, no implementation claimed. -->

# Ownership

This file owns replay original history with exact relationships for RecordedCut, ordered source facts and component map.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No current lookup replacing past mapping

# Integration

~~~text
Scoped RecordedCut, ordered source facts and component map
   ↓
Replay original history with exact relationships
   ↓
Authorized historical reconstruction view
~~~

# Scalability

Use bounded pages and a scoped historical reconstruction index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original historical reconstruction unchanged.

# Serialization

Versioned scope, RecordedCut, ordered source facts and component map, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Same-price component swap does not reconstruct history.
