<!-- Keep historical cost tied to source admission; planned design only, no implementation claimed. -->

# Ownership

This file owns keep historical cost tied to source admission for AssetCut, SourceFact and exact cost.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Cost source must qualify independently from financial posting

# Integration

~~~text
Scoped AssetCut, SourceFact and exact cost
   ↓
Keep historical cost tied to source admission
   ↓
Authorized historical cost view
~~~

# Scalability

Index scoped historical cost and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous historical cost unchanged.

# Serialization

Versioned scope, AssetCut, SourceFact and exact cost, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Valid cost link and absent journal receipt yield unconfirmed Ledger state.
