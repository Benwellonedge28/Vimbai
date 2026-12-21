<!-- Bind cursor to stable historical scope; planned design only, no implementation claimed. -->

# Ownership

This file owns bind cursor to stable historical scope for FixedCut, scope revision and canonical order key.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Cursor drift cannot skip changed component identity

# Integration

~~~text
Scoped FixedCut, scope revision and canonical order key
   ↓
Bind cursor to stable historical scope
   ↓
Authorized pagination review
~~~

# Scalability

Page scoped pagination under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous pagination unchanged.

# Serialization

Versioned scope, FixedCut, scope revision and canonical order key, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Book migration mismatch holds old paging view intact.
