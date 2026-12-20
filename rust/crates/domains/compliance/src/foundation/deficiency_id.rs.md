<!-- Retain open deficiency until owner re-test qualifies; planned design only, no implementation claimed. -->

# Ownership

This file owns retain open deficiency until owner re-test qualifies for DeficiencyRef and independent RetestProof.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Management status alone not closure

# Integration

~~~text
Scoped DeficiencyRef and independent RetestProof
   ↓
Retain open deficiency until owner re-test qualifies
   ↓
Authorized deficiency id review
~~~

# Scalability

Page indexed deficiency id records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior deficiency id status and immutable history.

# Serialization

Versioned scope, DeficiencyRef and independent RetestProof, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Failed retest remains open.
