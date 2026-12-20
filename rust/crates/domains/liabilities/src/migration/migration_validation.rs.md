<!-- Perform identity-level candidate reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns perform identity-level candidate reconciliation for LegacyCut, target edition and owner linkage map.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No activation prior to exact source matches

# Integration

~~~text
Scoped LegacyCut, target edition and owner linkage map
   ↓
Perform identity-level candidate reconciliation
   ↓
Authorized migration validation review
~~~

# Scalability

Page scoped migration validation under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous migration validation unchanged.

# Serialization

Versioned scope, LegacyCut, target edition and owner linkage map, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Same counts and values but swapped links explicitly rejected.
