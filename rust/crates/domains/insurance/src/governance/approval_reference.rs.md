<!-- Distinguish approval record from publication; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish approval record from publication for ApprovalRef and requested report edition.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No report release from missing approval

# Integration

~~~text
Scoped ApprovalRef and requested report edition
   ↓
Distinguish approval record from publication
   ↓
Authorized approval reference review
~~~

# Scalability

Page indexed approval reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior approval reference status and immutable history.

# Serialization

Versioned scope, ApprovalRef and requested report edition, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Archived draft remains undisclosed.
