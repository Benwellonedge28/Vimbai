<!-- Reconcile restriction lineage as part of balance; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile restriction lineage as part of balance for Observed and expected balances and RestrictionRevision.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Even equal money fails if qualified source restriction changes

# Integration

~~~text
Scoped Observed and expected balances and RestrictionRevision
   ↓
Reconcile restriction lineage as part of balance
   ↓
Authorized balance reconciliation view
~~~

# Scalability

Index scoped balance reconciliation and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior balance reconciliation unchanged.

# Serialization

Versioned scope, Observed and expected balances and RestrictionRevision, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Import one changed restriction fails identical total check.
