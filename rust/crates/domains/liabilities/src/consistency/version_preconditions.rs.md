<!-- Fence stale cached low-authority requests; planned design only, no implementation claimed. -->

# Ownership

This file owns fence stale cached low-authority requests for ExpectedVersion, current PolicyRev and owner signature.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Stale policy blocks new acceptance

# Integration

~~~text
Scoped ExpectedVersion, current PolicyRev and owner signature
   ↓
Fence stale cached low-authority requests
   ↓
Authorized version preconditions review
~~~

# Scalability

Page scoped version preconditions under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous version preconditions unchanged.

# Serialization

Versioned scope, ExpectedVersion, current PolicyRev and owner signature, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Rev4 draft with revoked rev5 current denied.
