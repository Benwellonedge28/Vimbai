<!-- Bind owned and leased records distinctly; planned design only, no implementation claimed. -->

# Ownership

This file owns bind owned and leased records distinctly for AssetId, TitleOrUseRef and scope.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Support unique scoped owner evidence with no inference from serial

# Integration

~~~text
Scoped AssetId, TitleOrUseRef and scope
   ↓
Bind owned and leased records distinctly
   ↓
Authorized ownership view
~~~

# Scalability

Index scoped ownership and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous ownership unchanged.

# Serialization

Versioned scope, AssetId, TitleOrUseRef and scope, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Same serial on owned and leased records does not merge rights.
