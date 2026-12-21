<!-- Bind asset type without title inference; planned design only, no implementation claimed. -->

# Ownership

This file owns bind asset type without title inference for ClassId and asset basis revision.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Type and ownership remain independently asserted

# Integration

~~~text
Scoped ClassId and asset basis revision
   ↓
Bind asset type without title inference
   ↓
Authorized asset types view
~~~

# Scalability

Index scoped asset types and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous asset types unchanged.

# Serialization

Versioned scope, ClassId and asset basis revision, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Leased and owned identical serials can both use the same qualified asset type.
