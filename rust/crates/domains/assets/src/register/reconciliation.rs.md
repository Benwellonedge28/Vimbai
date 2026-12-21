<!-- Compare complete register lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns compare complete register lineage for RegisterCut, target map and stable asset/component keys.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Match identities and revisions, not totals only

# Integration

~~~text
Scoped RegisterCut, target map and stable asset/component keys
   ↓
Compare complete register lineage
   ↓
Authorized reconciliation view
~~~

# Scalability

Index scoped reconciliation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous reconciliation unchanged.

# Serialization

Versioned scope, RegisterCut, target map and stable asset/component keys, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Equal value plus swapped links blocks activation.
