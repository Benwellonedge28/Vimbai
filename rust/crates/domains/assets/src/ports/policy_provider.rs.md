<!-- Expose frozen governing policy evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns expose frozen governing policy evidence only for PolicyRef, scoped class and version.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Lookup isn't an accounting effect or approval

# Integration

~~~text
Scoped PolicyRef, scoped class and version
   ↓
Expose frozen governing policy evidence only
   ↓
Authorized policy provider review
~~~

# Scalability

Page scoped policy provider under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous policy provider unchanged.

# Serialization

Versioned scope, PolicyRef, scoped class and version, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Asset acceptance distinct from Ledger verification.
