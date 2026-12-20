<!-- Keep stale basis distinct from approved replacement; planned design only, no implementation claimed. -->

# Ownership

This file owns keep stale basis distinct from approved replacement for PriorMeasureCut, refreshed cut and qualification refs.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Can read historic basis but not qualify new valuation

# Integration

~~~text
Scoped PriorMeasureCut, refreshed cut and qualification refs
   ↓
Keep stale basis distinct from approved replacement
   ↓
Authorized stale valuation detection review
~~~

# Scalability

Page scoped stale valuation detection under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous stale valuation detection unchanged.

# Serialization

Versioned scope, PriorMeasureCut, refreshed cut and qualification refs, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD1000 retained if refreshed USD700 evidence missing.
