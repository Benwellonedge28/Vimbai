<!-- Retain scoped legacy class aliases; planned design only, no implementation claimed. -->

# Ownership

This file owns retain scoped legacy class aliases for LegacyKey, canonical class and asset-rights scope.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Classification mapping does not merge owned and leased assets

# Integration

~~~text
Scoped LegacyKey, canonical class and asset-rights scope
   ↓
Retain scoped legacy class aliases
   ↓
Authorized classification mapping review
~~~

# Scalability

Page scoped classification mapping under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous classification mapping unchanged.

# Serialization

Versioned scope, LegacyKey, canonical class and asset-rights scope, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Shared serial remains two mapped register rows.
