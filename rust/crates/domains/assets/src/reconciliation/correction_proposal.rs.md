<!-- Stage linked correction without editing past history; planned design only, no implementation claimed. -->

# Ownership

This file owns stage linked correction without editing past history for DiscrepancyRef, proposed mapping and edition.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Candidate correction cannot activate itself

# Integration

~~~text
Scoped DiscrepancyRef, proposed mapping and edition
   ↓
Stage linked correction without editing past history
   ↓
Authorized correction proposal view
~~~

# Scalability

Use bounded pages and a scoped correction proposal index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original correction proposal unchanged.

# Serialization

Versioned scope, DiscrepancyRef, proposed mapping and edition, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Swapped mapping remains held pending qualified evidence.
