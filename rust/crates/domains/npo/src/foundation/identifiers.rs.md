<!-- Stable records and restriction keys; planned design only, no implementation claimed. -->

# Ownership

This file owns stable records and restriction keys for FundId, OrganisationId and RestrictionId.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Never infer same scope from names or totals

# Integration

~~~text
Scoped FundId, OrganisationId and RestrictionId
   ↓
Stable records and restriction keys
   ↓
Authorized identifiers view
~~~

# Scalability

Index scoped identifiers and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior identifiers unchanged.

# Serialization

Versioned scope, FundId, OrganisationId and RestrictionId, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Equal counts but changed restriction identity block cutover.
