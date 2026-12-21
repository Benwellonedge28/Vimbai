<!-- Preserve pending recognition state; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve pending recognition state for LiabilityStatus and explicit probability evidence.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Legacy estimated recognition does not authorize actual recognition

# Integration

~~~text
Scoped LiabilityStatus and explicit probability evidence
   ↓
Preserve pending recognition state
   ↓
Authorized liability state view
~~~

# Scalability

Index scoped liability state and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous liability state unchanged.

# Serialization

Versioned scope, LiabilityStatus and explicit probability evidence, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Missing evidence keeps USD80 estimate pending.
