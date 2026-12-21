<!-- Preserve exact denomination metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact denomination metadata for InstrumentRef, CurrencyId and exposure cut.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Separate currencies cannot sum absent approved conversion

# Integration

~~~text
Scoped InstrumentRef, CurrencyId and exposure cut
   ↓
Preserve exact denomination metadata
   ↓
Authorized denomination reference view
~~~

# Scalability

Use bounded pages and a scoped denomination reference index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original denomination reference unchanged.

# Serialization

Versioned scope, InstrumentRef, CurrencyId and exposure cut, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD and ZWG exposures remain independent without basis.
