<!-- Resolve exact scoped item without serial merging; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve exact scoped item without serial merging for BookScope, AssetId and optional serial hint.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No guessed disambiguation or cross-scope disclosure

# Integration

~~~text
Scoped BookScope, AssetId and optional serial hint
   ↓
Resolve exact scoped item without serial merging
   ↓
Authorized asset query review
~~~

# Scalability

Page scoped asset query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous asset query unchanged.

# Serialization

Versioned scope, BookScope, AssetId and optional serial hint, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Two same-serial records return separately by exact ID.
