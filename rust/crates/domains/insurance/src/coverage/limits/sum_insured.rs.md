<!-- Retain qualified ceiling distinct from unknown; planned design only, no implementation claimed. -->

# Ownership

This file owns retain qualified ceiling distinct from unknown for PolicyBoundRev and exact cap.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No missing-to-zero substitution

# Integration

~~~text
Scoped PolicyBoundRev and exact cap
   ↓
Retain qualified ceiling distinct from unknown
   ↓
Authorized sum insured review
~~~

# Scalability

Page indexed sum insured records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior sum insured status and immutable history.

# Serialization

Versioned scope, PolicyBoundRev and exact cap, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Explicit zero gives zero; unknown remains blocked.
