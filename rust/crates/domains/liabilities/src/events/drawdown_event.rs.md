<!-- Separate observed principal fact and cash allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns separate observed principal fact and cash allocation for EventId, exact principal and owner evidence.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Draft drawdown never authorizes or initiates payment

# Integration

~~~text
Scoped EventId, exact principal and owner evidence
   ↓
Separate observed principal fact and cash allocation
   ↓
Authorized drawdown event review
~~~

# Scalability

Page scoped drawdown event under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous drawdown event unchanged.

# Serialization

Versioned scope, EventId, exact principal and owner evidence, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD240 observed does not reduce principal absent qualified allocation.
