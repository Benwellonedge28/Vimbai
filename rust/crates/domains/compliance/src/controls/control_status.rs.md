<!-- Keep failed retest separate from manager status; planned design only, no implementation claimed. -->

# Ownership

This file owns keep failed retest separate from manager status for ControlStatusRef and independent review evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Manager done does not close failed retest

# Integration

~~~text
Scoped ControlStatusRef and independent review evidence
   ↓
Keep failed retest separate from manager status
   ↓
Authorized control status review
~~~

# Scalability

Page indexed control status records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior control status status and immutable history.

# Serialization

Versioned scope, ControlStatusRef and independent review evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Remains open and no automatic punishment.
