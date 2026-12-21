<!-- Store and read versioned candidate measurement facts; planned design only, no implementation claimed. -->

# Ownership

This file owns store and read versioned candidate measurement facts for MeasurementRef, recorded cutoff and source edition.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No erasure of qualified prior amounts

# Integration

~~~text
Scoped MeasurementRef, recorded cutoff and source edition
   ↓
Store and read versioned candidate measurement facts
   ↓
Authorized measurement repository review
~~~

# Scalability

Page scoped measurement repository under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous measurement repository unchanged.

# Serialization

Versioned scope, MeasurementRef, recorded cutoff and source edition, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD1000 remains while proposed 700 awaiting decision.
