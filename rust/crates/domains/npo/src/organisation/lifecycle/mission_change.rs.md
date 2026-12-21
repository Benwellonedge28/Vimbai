<!-- Version mission amendments independently; planned design only, no implementation claimed. -->

# Ownership

This file owns version mission amendments independently for MissionRevision, BoardEdition and approval receipt.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Amended mission cannot revive old governance approvals

# Integration

~~~text
Scoped MissionRevision, BoardEdition and approval receipt
   ↓
Version mission amendments independently
   ↓
Authorized mission change view
~~~

# Scalability

Index scoped mission change and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior mission change unchanged.

# Serialization

Versioned scope, MissionRevision, BoardEdition and approval receipt, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Prior mission stays available after an approved new edition.
