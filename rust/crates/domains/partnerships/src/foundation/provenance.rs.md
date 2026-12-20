<!-- Retain sources of partner attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns retain sources of partner attribution for SourceTxnRef, partner mapping and original operation.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Matching amount cannot cure mismatched partner lineage

# Integration

~~~text
Scoped SourceTxnRef, partner mapping and original operation
   ↓
Retain sources of partner attribution
   ↓
Authorized provenance view
~~~

# Scalability

Index scoped provenance and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior provenance unchanged.

# Serialization

Versioned scope, SourceTxnRef, partner mapping and original operation, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Swapped partner inferred from totals blocks migration.
