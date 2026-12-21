<!-- Bind responsible risk owner separately by Book; planned design only, no implementation claimed. -->

# Ownership

This file owns bind responsible risk owner separately by book for RiskId, OwnerRef and grant cut.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Other Book's owner cannot provide local approval

# Integration

~~~text
Scoped RiskId, OwnerRef and grant cut
   ↓
Bind responsible risk owner separately by Book
   ↓
Authorized risk owner view
~~~

# Scalability

Read scoped risk owner by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding risk owner state.

# Serialization

Versioned scope, RiskId, OwnerRef and grant cut, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same exposure across Books retains different authorities.
