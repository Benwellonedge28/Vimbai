<!-- Represent assignment independently from resolved status; planned design only, no implementation claimed. -->

# Ownership

This file owns represent assignment independently from resolved status for TreatmentRef and actor role evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Assignment never proves actual effect

# Integration

~~~text
Scoped TreatmentRef and actor role evidence
   ↓
Represent assignment independently from resolved status
   ↓
Authorized responsibility assignment review
~~~

# Scalability

Page indexed responsibility assignment records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior responsibility assignment status and immutable history.

# Serialization

Versioned scope, TreatmentRef and actor role evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Reviewed case remains unresolved.
