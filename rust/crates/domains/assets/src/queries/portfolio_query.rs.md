<!-- Keep portfolio source references at fixed cut; planned design only, no implementation claimed. -->

# Ownership

This file owns keep portfolio source references at fixed cut for PortfolioScope, cutoff and mapped component IDs.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Aggregate values cannot verify different owners

# Integration

~~~text
Scoped PortfolioScope, cutoff and mapped component IDs
   ↓
Keep portfolio source references at fixed cut
   ↓
Authorized portfolio query review
~~~

# Scalability

Page scoped portfolio query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous portfolio query unchanged.

# Serialization

Versioned scope, PortfolioScope, cutoff and mapped component IDs, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Equal total with swapped components must not certify portfolio.
