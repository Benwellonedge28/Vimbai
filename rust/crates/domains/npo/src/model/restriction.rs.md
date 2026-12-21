<!-- Preserve stable restriction and edition links; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve stable restriction and edition links for RestrictionId, Edition and exact affected scope.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Count equality is insufficient for migration

# Integration

~~~text
Scoped RestrictionId, Edition and exact affected scope
   ↓
Preserve stable restriction and edition links
   ↓
Authorized restriction view
~~~

# Scalability

Index scoped restriction and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior restriction unchanged.

# Serialization

Versioned scope, RestrictionId, Edition and exact affected scope, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** A changed restriction with equal row count blocks cutover.
