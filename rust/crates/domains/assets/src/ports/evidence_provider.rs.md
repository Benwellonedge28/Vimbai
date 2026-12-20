<!-- Read acquisition proof independently; planned design only, no implementation claimed. -->

# Ownership

This file owns read acquisition proof independently for SourceEvidenceRef, AssetScope and viewer rights.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not return unrelated documents or infer posting

# Integration

~~~text
Scoped SourceEvidenceRef, AssetScope and viewer rights
   ↓
Read acquisition proof independently
   ↓
Authorized evidence provider review
~~~

# Scalability

Page scoped evidence provider under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous evidence provider unchanged.

# Serialization

Versioned scope, SourceEvidenceRef, AssetScope and viewer rights, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Only source acceptance qualifies, no durable ledger status.
