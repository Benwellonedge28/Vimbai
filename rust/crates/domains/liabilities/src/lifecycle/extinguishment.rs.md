<!-- Require distinct evidence for remaining obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns require distinct evidence for remaining obligation for QualifiedAllocationRef and separate extinguishment decision.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Observed cash does not extinguish all components by default

# Integration

~~~text
Scoped QualifiedAllocationRef and separate extinguishment decision
   ↓
Require distinct evidence for remaining obligation
   ↓
Authorized extinguishment view
~~~

# Scalability

Page scoped extinguishment with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior extinguishment and scoped history.

# Serialization

Versioned scope, QualifiedAllocationRef and separate extinguishment decision, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** USD240 observed preserves unpaid USD800 plus USD30 after applied split.
