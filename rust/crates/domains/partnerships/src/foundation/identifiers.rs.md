<!-- Preserve stable partner and contribution identities; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve stable partner and contribution identities for PartnershipId, PartnerId and original ContributionId.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Never resolve imported partner using equivalent amount or display text

# Integration

~~~text
Scoped PartnershipId, PartnerId and original ContributionId
   ↓
Preserve stable partner and contribution identities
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

Versioned scope, PartnershipId, PartnerId and original ContributionId, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Different linked partner blocks cutover despite equal totals.
