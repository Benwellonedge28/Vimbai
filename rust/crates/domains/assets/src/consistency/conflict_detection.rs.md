<!-- Detect source relationship conflict explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns detect source relationship conflict explicitly for LegacyMap, candidate map and component scope.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not resolve by matching amount or null-to-zero

# Integration

~~~text
Scoped LegacyMap, candidate map and component scope
   ↓
Detect source relationship conflict explicitly
   ↓
Authorized conflict detection review
~~~

# Scalability

Page scoped conflict detection under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous conflict detection unchanged.

# Serialization

Versioned scope, LegacyMap, candidate map and component scope, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Two equal components swapped block projection.
