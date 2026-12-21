<!-- Read basis-specific measurement history; planned design only, no implementation claimed. -->

# Ownership

This file owns read basis-specific measurement history for MeasurementId, policy edition and exact cutoff.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Projection store cannot claim Ledger or retirement

# Integration

~~~text
Scoped MeasurementId, policy edition and exact cutoff
   ↓
Read basis-specific measurement history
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

Versioned scope, MeasurementId, policy edition and exact cutoff, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Previously measured USD100 stays available after later change.
