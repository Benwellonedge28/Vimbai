<!-- Track targets separately from achievements; planned design only, no implementation claimed. -->

# Ownership

This file owns track targets separately from achievements for ProgrammeId, plan target and observed result links.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Do not blend planned, registered and verified delivered counts

# Integration

~~~text
Scoped ProgrammeId, plan target and observed result links
   ↓
Track targets separately from achievements
   ↓
Authorized programme view
~~~

# Scalability

Index scoped programme and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior programme unchanged.

# Serialization

Versioned scope, ProgrammeId, plan target and observed result links, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Report 100 planned, 70 registered and 50 delivered independently.
