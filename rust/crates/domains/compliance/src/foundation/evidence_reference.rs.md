<!-- Validate scoped evidence before dereference; planned design only, no implementation claimed. -->

# Ownership

This file owns validate scoped evidence before dereference for EvidenceRef and active viewer grant.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Never reveal protected metadata on denial

# Integration

~~~text
Scoped EvidenceRef and active viewer grant
   ↓
Validate scoped evidence before dereference
   ↓
Authorized evidence reference review
~~~

# Scalability

Page indexed evidence reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior evidence reference status and immutable history.

# Serialization

Versioned scope, EvidenceRef and active viewer grant, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revoked viewer gets no record or label.
