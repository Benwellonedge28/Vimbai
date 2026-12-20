<!-- Track explicit rational holder quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns track explicit rational holder quantities for FractionBasis and owner evidence refs.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Missing holder basis remains unresolved rather than automatic allocation

# Integration

~~~text
Scoped FractionBasis and owner evidence refs
   ↓
Track explicit rational holder quantities
   ↓
Authorized fractional interests review
~~~

# Scalability

Page scoped fractional interests under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous fractional interests unchanged.

# Serialization

Versioned scope, FractionBasis and owner evidence refs, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Matching serial does not aggregate distinct legal interests.
