<!-- Require exact term consent references; planned design only, no implementation claimed. -->

# Ownership

This file owns require exact term consent references for ApprovalEvidence, AgreementEdition and scope.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Stale or unrelated consent cannot admit new holder change

# Integration

~~~text
Scoped ApprovalEvidence, AgreementEdition and scope
   ↓
Require exact term consent references
   ↓
Authorized consent evidence view
~~~

# Scalability

Index scoped consent evidence and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior consent evidence unchanged.

# Serialization

Versioned scope, ApprovalEvidence, AgreementEdition and scope, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Valuation by July cannot compensate for absent consent.
