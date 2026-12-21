<!-- Conserve original obligation across applied invoice stages; planned design only, no implementation claimed. -->

# Ownership

This file owns conserve original obligation across applied invoice stages for ServiceFact, billed refs and exact balance.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No double counting overlapping liability components

# Integration

~~~text
Scoped ServiceFact, billed refs and exact balance
   ↓
Conserve original obligation across applied invoice stages
   ↓
Authorized invariant validation review
~~~

# Scalability

Page scoped invariant validation under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous invariant validation unchanged.

# Serialization

Versioned scope, ServiceFact, billed refs and exact balance, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD100 = USD80 billed plus USD20 unbilled.
