<!-- Bind fund balance to permitted programme; planned design only, no implementation claimed. -->

# Ownership

This file owns bind fund balance to permitted programme for FundId, RestrictionVersion and ProgrammeId.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Only scoped available amount can qualify as eligible balance

# Integration

~~~text
Scoped FundId, RestrictionVersion and ProgrammeId
   ↓
Bind fund balance to permitted programme
   ↓
Authorized fund view
~~~

# Scalability

Index scoped fund and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior fund unchanged.

# Serialization

Versioned scope, FundId, RestrictionVersion and ProgrammeId, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** USD100 restricted less USD70 committed leaves USD30 for A.
