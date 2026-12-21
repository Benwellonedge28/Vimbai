<!-- Read obligation and linked billing separately; planned design only, no implementation claimed. -->

# Ownership

This file owns read obligation and linked billing separately for ObligationRef, supplier and allocation cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No double-counting correlated invoice

# Integration

~~~text
Scoped ObligationRef, supplier and allocation cut
   ↓
Read obligation and linked billing separately
   ↓
Authorized obligation query review
~~~

# Scalability

Page scoped obligation query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous obligation query unchanged.

# Serialization

Versioned scope, ObligationRef, supplier and allocation cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD100 decomposes to 80 invoiced and 20 unbilled.
