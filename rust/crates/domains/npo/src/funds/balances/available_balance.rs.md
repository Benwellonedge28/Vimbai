<!-- Publish eligible availability separately; planned design only, no implementation claimed. -->

# Ownership

This file owns publish eligible availability separately for ProgrammeId and exact committed-cut balance.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

No committed-release or actual money inference from availability

# Integration

~~~text
Scoped ProgrammeId and exact committed-cut balance
   ↓
Publish eligible availability separately
   ↓
Authorized available balance view
~~~

# Scalability

Index scoped available balance and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior available balance unchanged.

# Serialization

Versioned scope, ProgrammeId and exact committed-cut balance, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Request USD40 cannot fully apply at USD30 availability.
