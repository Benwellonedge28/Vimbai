<!-- Resolve duplicate candidates from explicit provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve duplicate candidates from explicit provenance for SourceRows, exact scoped keys and approval evidence.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not merge using display name or equal balances

# Integration

~~~text
Scoped SourceRows, exact scoped keys and approval evidence
   ↓
Resolve duplicate candidates from explicit provenance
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

Versioned scope, SourceRows, exact scoped keys and approval evidence, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Two unrelated supplier IDs stay distinct.
