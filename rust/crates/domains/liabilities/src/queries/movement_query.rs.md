<!-- Read outcome using original identity; planned design only, no implementation claimed. -->

# Ownership

This file owns read outcome using original identity for OperationId, owner result and evidence cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No second application or changed intent lookup

# Integration

~~~text
Scoped OperationId, owner result and evidence cut
   ↓
Read outcome using original identity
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

Versioned scope, OperationId, owner result and evidence cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Lost reply resolves original effect once.
