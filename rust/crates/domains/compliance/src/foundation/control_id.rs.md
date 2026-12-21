<!-- Keep control ID and reviewed edition separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep control id and reviewed edition separate for ControlRef and FrameworkCut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Same display cannot interchange qualified controls

# Integration

~~~text
Scoped ControlRef and FrameworkCut
   ↓
Keep control ID and reviewed edition separate
   ↓
Authorized control id review
~~~

# Scalability

Page indexed control id records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior control id status and immutable history.

# Serialization

Versioned scope, ControlRef and FrameworkCut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Missing effective applicability blocks findings.
