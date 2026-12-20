<!-- Preserve source amount and exact qualified conversion evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve source amount and exact qualified conversion evidence for RawAmount, canonical amount and conversion approval.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Decimal equivalence cannot hide different source mapping

# Integration

~~~text
Scoped RawAmount, canonical amount and conversion approval
   ↓
Preserve source amount and exact qualified conversion evidence
   ↓
Authorized decimal conversion review
~~~

# Scalability

Page scoped decimal conversion under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous decimal conversion unchanged.

# Serialization

Versioned scope, RawAmount, canonical amount and conversion approval, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Equal converted value with swapped links remains rejected.
