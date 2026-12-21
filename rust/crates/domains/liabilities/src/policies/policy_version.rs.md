<!-- Freeze original policy version across replay; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze original policy version across replay for PolicyRev, observed cut and confirmed operation.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Cached rev4 cannot occupy current rev5 authority

# Integration

~~~text
Scoped PolicyRev, observed cut and confirmed operation
   ↓
Freeze original policy version across replay
   ↓
Authorized policy version review
~~~

# Scalability

Page scoped policy version under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous policy version unchanged.

# Serialization

Versioned scope, PolicyRev, observed cut and confirmed operation, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Revocation blocks fresh settlement without erasing old candidate.
