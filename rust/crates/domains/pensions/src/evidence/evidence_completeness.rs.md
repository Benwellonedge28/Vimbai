<!-- Track expected and confirmed partial receipts independently; planned design only, no implementation claimed. -->

# Ownership

This file owns track expected and confirmed partial receipts independently for ExpectedTotal and evidence count cut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Approved plan not proof of money observed

# Integration

~~~text
Scoped ExpectedTotal and evidence count cut
   ↓
Track expected and confirmed partial receipts independently
   ↓
Authorized evidence completeness review
~~~

# Scalability

Page indexed evidence completeness records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior evidence completeness status and immutable history.

# Serialization

Versioned scope, ExpectedTotal and evidence count cut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 100 due,80 received and 20 open.
