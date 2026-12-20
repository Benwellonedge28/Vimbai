<!-- Record liability events by exact scope and stable source; planned design only, no implementation claimed. -->

# Ownership

This file owns record liability events by exact scope and stable source for EventId, liability identity and source refs.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Contract label cannot collapse distinct obligations

# Integration

~~~text
Scoped EventId, liability identity and source refs
   ↓
Record liability events by exact scope and stable source
   ↓
Authorized liability event review
~~~

# Scalability

Page scoped liability event under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous liability event unchanged.

# Serialization

Versioned scope, EventId, liability identity and source refs, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** L1 and L2 remain separate through replay.
