<!-- Preserve department assignment history; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve department assignment history for OldDepartment, NewDepartment and recorded cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Assignment reclassification is not physical delivery proof

# Integration

~~~text
Scoped OldDepartment, NewDepartment and recorded cut
   ↓
Preserve department assignment history
   ↓
Authorized department transfer review
~~~

# Scalability

Page scoped department transfer under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous department transfer unchanged.

# Serialization

Versioned scope, OldDepartment, NewDepartment and recorded cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Successor record never replaces earlier department mapping.
