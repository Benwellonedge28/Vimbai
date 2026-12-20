<!-- Read candidate and approved amounts by named cut; planned design only, no implementation claimed. -->

# Ownership

This file owns read candidate and approved amounts by named cut for BasisCut, valuation revision and scope.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not replace older value from latest dashboard

# Integration

~~~text
Scoped BasisCut, valuation revision and scope
   ↓
Read candidate and approved amounts by named cut
   ↓
Authorized as of measurement review
~~~

# Scalability

Page scoped as of measurement under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous as of measurement unchanged.

# Serialization

Versioned scope, BasisCut, valuation revision and scope, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD1000 previous remains available while later 700 proposed.
