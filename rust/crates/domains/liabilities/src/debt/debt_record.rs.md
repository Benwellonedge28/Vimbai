<!-- Retain instrument term record separately from projection; planned design only, no implementation claimed. -->

# Ownership

This file owns retain instrument term record separately from projection for InstrumentRef, original agreed schedule and recorded version.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Do not force globally assumed monthly schedule onto contract

# Integration

~~~text
Scoped InstrumentRef, original agreed schedule and recorded version
   ↓
Retain instrument term record separately from projection
   ↓
Authorized debt record view
~~~

# Scalability

Page scoped debt record with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior debt record and scoped history.

# Serialization

Versioned scope, InstrumentRef, original agreed schedule and recorded version, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** All irregular due installments remain as recorded.
