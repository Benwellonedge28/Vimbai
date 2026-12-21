<!-- Bind committee and report audiences independently; planned design only, no implementation claimed. -->

# Ownership

This file owns bind committee and report audiences independently for CommitteeId and current report recipient grant.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Committee status not perpetual permission

# Integration

~~~text
Scoped CommitteeId and current report recipient grant
   ↓
Bind committee and report audiences independently
   ↓
Authorized committee reference review
~~~

# Scalability

Page indexed committee reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior committee reference status and immutable history.

# Serialization

Versioned scope, CommitteeId and current report recipient grant, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revoked viewer denied names and payload.
