<!-- Record starting commitment distinct from settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns record starting commitment distinct from settlement for ContributionCommitmentRef and EvidenceCut.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Initial agreed amount is not actual capital received

# Integration

~~~text
Scoped ContributionCommitmentRef and EvidenceCut
   ↓
Record starting commitment distinct from settlement
   ↓
Authorized initial contributions view
~~~

# Scalability

Index scoped initial contributions and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior initial contributions unchanged.

# Serialization

Versioned scope, ContributionCommitmentRef and EvidenceCut, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** USD60 evidenced does not transform whole USD100 commitment.
