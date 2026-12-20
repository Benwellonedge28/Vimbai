<!-- Record acquisition evidence independent of posting; planned design only, no implementation claimed. -->

# Ownership

This file owns record acquisition evidence independent of posting for AssetId, acquisition scope and accepted source ref.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Only a qualified record supports register addition; journal proof separate

# Integration

~~~text
Scoped AssetId, acquisition scope and accepted source ref
   ↓
Record acquisition evidence independent of posting
   ↓
Authorized acquisition view
~~~

# Scalability

Index scoped acquisition and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous acquisition unchanged.

# Serialization

Versioned scope, AssetId, acquisition scope and accepted source ref, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Accepted physical asset remains unposted absent durable proof.
