<!-- Keep typed amendment lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns keep typed amendment lineage for OriginalRef, approved change and expected revision.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

A stale offline amendment cannot change authoritative record

# Integration

~~~text
Scoped OriginalRef, approved change and expected revision
   ↓
Keep typed amendment lineage
   ↓
Authorized amendments view
~~~

# Scalability

Index scoped amendments and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous amendments unchanged.

# Serialization

Versioned scope, OriginalRef, approved change and expected revision, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Fresh rev5 policy refuses stale rev4 draft.
