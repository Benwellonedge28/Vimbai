<!-- Resolve qualified depreciation policy at cut; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve qualified depreciation policy at cut for AssetClassEdition and policy validity window.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No fallback to silent write-off

# Integration

~~~text
Scoped AssetClassEdition and policy validity window
   ↓
Resolve qualified depreciation policy at cut
   ↓
Authorized policy resolution review
~~~

# Scalability

Page scoped policy resolution under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous policy resolution unchanged.

# Serialization

Versioned scope, AssetClassEdition and policy validity window, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** At residual active status unchanged.
