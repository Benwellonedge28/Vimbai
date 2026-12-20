<!-- Bind current branch authority; planned design only, no implementation claimed. -->

# Ownership

This file owns bind current branch authority for BranchId, BoardEdition and granted scope.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

A branch relationship alone cannot grant signing rights

# Integration

~~~text
Scoped BranchId, BoardEdition and granted scope
   ↓
Bind current branch authority
   ↓
Authorized branch binding view
~~~

# Scalability

Index scoped branch binding and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior branch binding unchanged.

# Serialization

Versioned scope, BranchId, BoardEdition and granted scope, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Removed signatory cannot use earlier branch scope for release.
