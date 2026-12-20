<!-- Verify authority from current owner revision; planned design only, no implementation claimed. -->

# Ownership

This file owns verify authority from current owner revision for PolicyEdition, Book and authorization scope.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Cached outcome cannot authorize new current effect

# Integration

~~~text
Scoped PolicyEdition, Book and authorization scope
   ↓
Verify authority from current owner revision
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

Versioned scope, PolicyEdition, Book and authorization scope, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Rev5 blocks rev4 offline proposal without deleting it.
