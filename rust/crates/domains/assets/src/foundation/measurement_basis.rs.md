<!-- Version measurement basis independently; planned design only, no implementation claimed. -->

# Ownership

This file owns version measurement basis independently for BasisType, cost, residual and source revision.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Exact amounts do not decide retirement or posting

# Integration

~~~text
Scoped BasisType, cost, residual and source revision
   ↓
Version measurement basis independently
   ↓
Authorized measurement basis view
~~~

# Scalability

Index scoped measurement basis and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous measurement basis unchanged.

# Serialization

Versioned scope, BasisType, cost, residual and source revision, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD1000 cost and USD100 residual remain traceable to basis edition.
