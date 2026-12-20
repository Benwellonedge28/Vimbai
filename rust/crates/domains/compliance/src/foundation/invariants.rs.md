<!-- Verify idempotency and original lineage together; planned design only, no implementation claimed. -->

# Ownership

This file owns verify idempotency and original lineage together for OpId, prior outcome and evidence mapping.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Count equality not identity equality

# Integration

~~~text
Scoped OpId, prior outcome and evidence mapping
   ↓
Verify idempotency and original lineage together
   ↓
Authorized invariants review
~~~

# Scalability

Page indexed invariants records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior invariants status and immutable history.

# Serialization

Versioned scope, OpId, prior outcome and evidence mapping, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Original outcome recovered once, changed mapping fails.
