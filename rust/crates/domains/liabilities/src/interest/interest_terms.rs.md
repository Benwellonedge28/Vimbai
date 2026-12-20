<!-- Preserve complete agreed interest term references; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve complete agreed interest term references for InstrumentId, rate edition and calendar basis.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Result remains unavailable if agreed term evidence missing

# Integration

~~~text
Scoped InstrumentId, rate edition and calendar basis
   ↓
Preserve complete agreed interest term references
   ↓
Authorized interest terms view
~~~

# Scalability

Page scoped interest terms with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior interest terms and scoped history.

# Serialization

Versioned scope, InstrumentId, rate edition and calendar basis, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Original irregular dates retained rather than forced to monthly.
