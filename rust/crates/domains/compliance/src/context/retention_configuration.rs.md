<!-- Keep hold precedence independent of request expiry; planned design only, no implementation claimed. -->

# Ownership

This file owns keep hold precedence independent of request expiry for HoldRef, request and policy edition.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Deletion command does not erase while held

# Integration

~~~text
Scoped HoldRef, request and policy edition
   ↓
Keep hold precedence independent of request expiry
   ↓
Authorized retention configuration review
~~~

# Scalability

Page indexed retention configuration records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior retention configuration status and immutable history.

# Serialization

Versioned scope, HoldRef, request and policy edition, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** RequestPending/Held until authoritative decision.
