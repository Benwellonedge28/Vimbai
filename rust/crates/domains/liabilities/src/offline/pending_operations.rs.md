<!-- Queue only scoped evidence with stable original id; planned design only, no implementation claimed. -->

# Ownership

This file owns queue only scoped evidence with stable original id for PendingIntent, OpId and original scope.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Approval on reconnect must be current and authoritative

# Integration

~~~text
Scoped PendingIntent, OpId and original scope
   ↓
Queue only scoped evidence with stable original id
   ↓
Authorized pending operations review
~~~

# Scalability

Page scoped pending operations under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous pending operations unchanged.

# Serialization

Versioned scope, PendingIntent, OpId and original scope, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Known prior commit resolves without reexecution.
