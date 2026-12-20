<!-- Persist original commands and retry evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns persist original commands and retry evidence for OriginalOpId, expected digest and policy epoch.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Unknown result cannot authorize fresh effect

# Integration

~~~text
Scoped OriginalOpId, expected digest and policy epoch
   ↓
Persist original commands and retry evidence
   ↓
Authorized transaction context review
~~~

# Scalability

Page scoped transaction context under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous transaction context unchanged.

# Serialization

Versioned scope, OriginalOpId, expected digest and policy epoch, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Known prior commit resolves without new application.
