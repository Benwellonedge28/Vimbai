<!-- Check sensitivity and active reader before collection readback; planned design only, no implementation claimed. -->

# Ownership

This file owns check sensitivity and active reader before collection readback for EvidencePolicies and ViewerGrantRev.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not reveal names when revoked

# Integration

~~~text
Scoped EvidencePolicies and ViewerGrantRev
   ↓
Check sensitivity and active reader before collection readback
   ↓
Authorized evidence configuration review
~~~

# Scalability

Page indexed evidence configuration records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior evidence configuration status and immutable history.

# Serialization

Versioned scope, EvidencePolicies and ViewerGrantRev, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Missing owner provider visibly blocked.
