<!-- Represent missing evidence explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns represent missing evidence explicitly for Signed assessor reference and probability quality flag.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Absent and explicitly false cannot be coerced into qualified true

# Integration

~~~text
Scoped Signed assessor reference and probability quality flag
   ↓
Represent missing evidence explicitly
   ↓
Authorized uncertainty view
~~~

# Scalability

Page scoped uncertainty with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior uncertainty and scoped history.

# Serialization

Versioned scope, Signed assessor reference and probability quality flag, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Missing probability retains USD80 as unqualified estimate.
