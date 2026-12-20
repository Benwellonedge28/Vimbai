<!-- Verify each asset and component mapping independently; planned design only, no implementation claimed. -->

# Ownership

This file owns verify each asset and component mapping independently for ReadbackCut and matching source proof.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No production effects from evidence review

# Integration

~~~text
Scoped ReadbackCut and matching source proof
   ↓
Verify each asset and component mapping independently
   ↓
Authorized reconciliation verification review
~~~

# Scalability

Page scoped reconciliation verification under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous reconciliation verification unchanged.

# Serialization

Versioned scope, ReadbackCut and matching source proof, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Swap of component edges fails proposed gate.
