<!-- Apply Book scope before grouping filters; planned design only, no implementation claimed. -->

# Ownership

This file owns apply book scope before grouping filters for BookScope and approved filters.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Filter does not expose foreign existence or amounts

# Integration

~~~text
Scoped BookScope and approved filters
   ↓
Apply Book scope before grouping filters
   ↓
Authorized filters review
~~~

# Scalability

Page scoped filters under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous filters unchanged.

# Serialization

Versioned scope, BookScope and approved filters, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Foreign Book L1 query remains denied.
