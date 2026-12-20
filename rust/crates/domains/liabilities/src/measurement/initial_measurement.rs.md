<!-- Bind original liability basis to qualified terms; planned design only, no implementation claimed. -->

# Ownership

This file owns bind original liability basis to qualified terms for ContractRevision, basis evidence cut and exact amount.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Do not overwrite initial basis from subsequent policy decision

# Integration

~~~text
Scoped ContractRevision, basis evidence cut and exact amount
   ↓
Bind original liability basis to qualified terms
   ↓
Authorized initial measurement view
~~~

# Scalability

Page scoped initial measurement with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior initial measurement and scoped history.

# Serialization

Versioned scope, ContractRevision, basis evidence cut and exact amount, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** USD1000 original remains even with approved USD300 partial change.
