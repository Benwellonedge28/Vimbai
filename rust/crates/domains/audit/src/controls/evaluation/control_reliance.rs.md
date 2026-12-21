<!-- Constrain reliance to qualified evidence dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns constrain reliance to qualified evidence dimension for RelianceCut, design proof and execution state.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Reliance not broader than operating evidence

# Integration

~~~text
Scoped RelianceCut, design proof and execution state
   ↓
Constrain reliance to qualified evidence dimension
   ↓
Authorized control reliance review
~~~

# Scalability

Page indexed control reliance records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior control reliance status and immutable history.

# Serialization

Versioned scope, RelianceCut, design proof and execution state, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Unobserved periods block operative reliance.
