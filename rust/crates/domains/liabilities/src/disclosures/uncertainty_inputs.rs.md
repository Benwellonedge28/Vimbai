<!-- Preserve original uncertainty input state; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve original uncertainty input state for ModelCut, explicit probability source and available status.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Invalid input cannot silently become probable

# Integration

~~~text
Scoped ModelCut, explicit probability source and available status
   ↓
Preserve original uncertainty input state
   ↓
Authorized uncertainty inputs review
~~~

# Scalability

Page scoped uncertainty inputs under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous uncertainty inputs unchanged.

# Serialization

Versioned scope, ModelCut, explicit probability source and available status, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Unknown blocks new assessment despite legacy result.
