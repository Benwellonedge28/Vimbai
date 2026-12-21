<!-- Preserve record classification and temporal qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve record classification and temporal qualification for MovementCut, source policy and original OpId.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Records are disclosure facts not payment directions

# Integration

~~~text
Scoped MovementCut, source policy and original OpId
   ↓
Preserve record classification and temporal qualification
   ↓
Authorized liability movements review
~~~

# Scalability

Page scoped liability movements under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous liability movements unchanged.

# Serialization

Versioned scope, MovementCut, source policy and original OpId, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Prior publication unchanged after backdated correction.
