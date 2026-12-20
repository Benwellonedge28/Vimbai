<!-- Require registered evidence for duplicates; planned design only, no implementation claimed. -->

# Ownership

This file owns require registered evidence for duplicates for Candidate IDs, source receipts and operator decision.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Value-only duplication not proof of identity

# Integration

~~~text
Scoped Candidate IDs, source receipts and operator decision
   ↓
Require registered evidence for duplicates
   ↓
Authorized duplicate resolution review
~~~

# Scalability

Page scoped duplicate resolution under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous duplicate resolution unchanged.

# Serialization

Versioned scope, Candidate IDs, source receipts and operator decision, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Equal-component values require surviving source IDs.
