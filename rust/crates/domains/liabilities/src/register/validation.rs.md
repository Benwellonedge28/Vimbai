<!-- Validate scope and recognition independently; planned design only, no implementation claimed. -->

# Ownership

This file owns validate scope and recognition independently for LiabilityId, BookId and scope-specific Accounting evidence.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Wrong Book or missing confirmation means no admitted recognition

# Integration

~~~text
Scoped LiabilityId, BookId and scope-specific Accounting evidence
   ↓
Validate scope and recognition independently
   ↓
Authorized validation view
~~~

# Scalability

Index scoped validation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous validation unchanged.

# Serialization

Versioned scope, LiabilityId, BookId and scope-specific Accounting evidence, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** L1 retargeted to another Book remains prior status.
