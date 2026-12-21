<!-- Detect stale quote provenance without replacing it; planned design only, no implementation claimed. -->

# Ownership

This file owns detect stale quote provenance without replacing it for QuoteRevision, cached cut and approved current scope.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Never assume FX on reconnect

# Integration

~~~text
Scoped QuoteRevision, cached cut and approved current scope
   ↓
Detect stale quote provenance without replacing it
   ↓
Authorized stale rate detection review
~~~

# Scalability

Page scoped stale rate detection under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous stale rate detection unchanged.

# Serialization

Versioned scope, QuoteRevision, cached cut and approved current scope, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Rev4 rate remains historical, rev5 blocks use.
