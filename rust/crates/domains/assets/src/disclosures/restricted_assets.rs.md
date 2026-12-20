<!-- Retain scoped restriction separately from ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns retain scoped restriction separately from ownership for AssetId, restriction proof and owner status.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Encumbrance or restriction cannot imply title transfer

# Integration

~~~text
Scoped AssetId, restriction proof and owner status
   ↓
Retain scoped restriction separately from ownership
   ↓
Authorized restricted assets review
~~~

# Scalability

Page scoped restricted assets under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous restricted assets unchanged.

# Serialization

Versioned scope, AssetId, restriction proof and owner status, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Same serial records may have different named restrictions.
