<!-- Separate covered interest from principal and other charges; planned design only, no implementation claimed. -->

# Ownership

This file owns separate covered interest from principal and other charges for ObservationRef and qualified component allocation.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No residual arithmetic creates unstated interest claim

# Integration

~~~text
Scoped ObservationRef and qualified component allocation
   ↓
Separate covered interest from principal and other charges
   ↓
Authorized interest allocation view
~~~

# Scalability

Page scoped interest allocation with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior interest allocation and scoped history.

# Serialization

Versioned scope, ObservationRef and qualified component allocation, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** USD40 eligible charges stays separate from USD200 principal.
