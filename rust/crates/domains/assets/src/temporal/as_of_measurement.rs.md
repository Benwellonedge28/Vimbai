<!-- Read basis and residual at one named cut; planned design only, no implementation claimed. -->

# Ownership

This file owns read basis and residual at one named cut for AssetCut, measurement edition and schedule proof.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No future valuation retrojected into earlier cut

# Integration

~~~text
Scoped AssetCut, measurement edition and schedule proof
   ↓
Read basis and residual at one named cut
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

Versioned scope, AssetCut, measurement edition and schedule proof, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD100 remains earlier reference after later estimate.
