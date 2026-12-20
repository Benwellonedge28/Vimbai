<!-- Bind accrual to exact original obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns bind accrual to exact original obligation for ServiceRef, supplier and event cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Invoice cannot create duplicate underlying obligation

# Integration

~~~text
Scoped ServiceRef, supplier and event cut
   ↓
Bind accrual to exact original obligation
   ↓
Authorized accrual event review
~~~

# Scalability

Page scoped accrual event under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous accrual event unchanged.

# Serialization

Versioned scope, ServiceRef, supplier and event cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD100 original divides into USD80 invoiced and USD20 unbilled.
