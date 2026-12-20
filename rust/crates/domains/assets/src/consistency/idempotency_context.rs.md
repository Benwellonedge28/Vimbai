<!-- Resolve scoped retries by digest; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve scoped retries by digest for OperationId, scope, canonical payload and prior receipt.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Same OpId altered semantics conflicts

# Integration

~~~text
Scoped OperationId, scope, canonical payload and prior receipt
   ↓
Resolve scoped retries by digest
   ↓
Authorized idempotency context review
~~~

# Scalability

Page scoped idempotency context under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous idempotency context unchanged.

# Serialization

Versioned scope, OperationId, scope, canonical payload and prior receipt, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Lost reply original resolve once.
