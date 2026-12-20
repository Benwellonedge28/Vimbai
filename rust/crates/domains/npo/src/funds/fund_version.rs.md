<!-- Preserve active and historical fund editions; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve active and historical fund editions for FundId, fund revision and board approval edition.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Old approvals cannot sign changed fund versions

# Integration

~~~text
Scoped FundId, fund revision and board approval edition
   ↓
Preserve active and historical fund editions
   ↓
Authorized fund version view
~~~

# Scalability

Index scoped fund version and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior fund version unchanged.

# Serialization

Versioned scope, FundId, fund revision and board approval edition, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Current authority rejected and prior receipt retained.
