<!-- Preserve imported opening balances by item; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve imported opening balances by item for OpeningCut, AssetId and scoped exact basis.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Import each identity and original component map before aggregate comparison

# Integration

~~~text
Scoped OpeningCut, AssetId and scoped exact basis
   ↓
Preserve imported opening balances by item
   ↓
Authorized opening balances view
~~~

# Scalability

Index scoped opening balances and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous opening balances unchanged.

# Serialization

Versioned scope, OpeningCut, AssetId and scoped exact basis, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Equal aggregate cost with swapped IDs is rejected.
