<!-- Keep exception status separate from accounting confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns keep exception status separate from accounting confirmation for ExceptionRef and observed accounting event.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Request is not committed Ledger receipt

# Integration

~~~text
Scoped ExceptionRef and observed accounting event
   ↓
Keep exception status separate from accounting confirmation
   ↓
Authorized exception id review
~~~

# Scalability

Page indexed exception id records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior exception id status and immutable history.

# Serialization

Versioned scope, ExceptionRef and observed accounting event, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Pending displayed rather than posted.
