<!-- Preserve roundtrip register identities; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve roundtrip register identities for AssetReadCut, scoped stable keys and receipt.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No commit or replay promised by a successful query

# Integration

~~~text
Scoped AssetReadCut, scoped stable keys and receipt
   ↓
Preserve roundtrip register identities
   ↓
Authorized asset repository review
~~~

# Scalability

Page scoped asset repository under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous asset repository unchanged.

# Serialization

Versioned scope, AssetReadCut, scoped stable keys and receipt, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Equal total with swapped components fails cross-store readback.
