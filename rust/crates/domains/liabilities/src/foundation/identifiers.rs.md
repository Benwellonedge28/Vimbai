<!-- Identify obligations independently of contract; planned design only, no implementation claimed. -->

# Ownership

This file owns identify obligations independently of contract for ContractRevision, scoped source obligation IDs.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

One contract can bind separate stable obligations

# Integration

~~~text
Scoped ContractRevision, scoped source obligation IDs
   ↓
Identify obligations independently of contract
   ↓
Authorized identifiers view
~~~

# Scalability

Index scoped identifiers and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous identifiers unchanged.

# Serialization

Versioned scope, ContractRevision, scoped source obligation IDs, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD100 and USD50 keep two identities after replay.
