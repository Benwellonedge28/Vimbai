<!-- Require exact transition revision; planned design only, no implementation claimed. -->

# Ownership

This file owns require exact transition revision for TransitionId, previous status and EvidenceRef.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Original commit operation and digest determine result

# Integration

~~~text
Scoped TransitionId, previous status and EvidenceRef
   ↓
Require exact transition revision
   ↓
Authorized transitions view
~~~

# Scalability

Index scoped transitions and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous transitions unchanged.

# Serialization

Versioned scope, TransitionId, previous status and EvidenceRef, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Changed scope replay conflicts instead of producing a second transition.
