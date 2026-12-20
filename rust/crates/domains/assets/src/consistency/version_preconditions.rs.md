<!-- Check changed component version before qualifying import; planned design only, no implementation claimed. -->

# Ownership

This file owns check changed component version before qualifying import for ComponentId, version fence and recorded cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Version conflict denies adoption regardless of total equivalence

# Integration

~~~text
Scoped ComponentId, version fence and recorded cut
   ↓
Check changed component version before qualifying import
   ↓
Authorized version preconditions review
~~~

# Scalability

Page scoped version preconditions under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous version preconditions unchanged.

# Serialization

Versioned scope, ComponentId, version fence and recorded cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Swapped components remain rejected.
