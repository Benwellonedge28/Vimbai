<!-- Preserve semantic application identity across retries; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve semantic application identity across retries for OpId, scope, amount and payload digest.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Changed currency or recipient conflicts

# Integration

~~~text
Scoped OpId, scope, amount and payload digest
   ↓
Preserve semantic application identity across retries
   ↓
Authorized operation identity review
~~~

# Scalability

Page scoped operation identity under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous operation identity unchanged.

# Serialization

Versioned scope, OpId, scope, amount and payload digest, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Same receipt after lost reply applies once.
