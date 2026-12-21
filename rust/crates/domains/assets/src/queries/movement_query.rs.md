<!-- Read movement by original durable operation; planned design only, no implementation claimed. -->

# Ownership

This file owns read movement by original durable operation for Scoped OpId and expected digest.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Query never replays or actuates movement

# Integration

~~~text
Scoped Scoped OpId and expected digest
   ↓
Read movement by original durable operation
   ↓
Authorized movement query review
~~~

# Scalability

Page scoped movement query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous movement query unchanged.

# Serialization

Versioned scope, Scoped OpId and expected digest, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Lost response returns original result only.
