<!-- Preserve contingent evidence as separate status; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve contingent evidence as separate status for ContingencyRef and qualified observations.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Potential exposure not settled or certain

# Integration

~~~text
Scoped ContingencyRef and qualified observations
   ↓
Preserve contingent evidence as separate status
   ↓
Authorized contingent exposure review
~~~

# Scalability

Page indexed contingent exposure records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior contingent exposure status and immutable history.

# Serialization

Versioned scope, ContingencyRef and qualified observations, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Missing input leaves candidate uncertain.
