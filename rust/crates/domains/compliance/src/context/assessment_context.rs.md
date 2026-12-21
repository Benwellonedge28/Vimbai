<!-- Separate Accounting request evidence from durable confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns separate accounting request evidence from durable confirmation for AssessmentScope and Ledger proof status.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Event of request only pending

# Integration

~~~text
Scoped AssessmentScope and Ledger proof status
   ↓
Separate Accounting request evidence from durable confirmation
   ↓
Authorized assessment context review
~~~

# Scalability

Page indexed assessment context records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior assessment context status and immutable history.

# Serialization

Versioned scope, AssessmentScope and Ledger proof status, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** No posting without owner receipt.
