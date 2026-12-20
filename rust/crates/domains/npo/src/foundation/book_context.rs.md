<!-- Bind fund lookup to owning Book; planned design only, no implementation claimed. -->

# Ownership

This file owns bind fund lookup to owning book for BookId, FundId and ProgrammeId.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Another Book or programme cannot borrow eligibility

# Integration

~~~text
Scoped BookId, FundId and ProgrammeId
   ↓
Bind fund lookup to owning Book
   ↓
Authorized book context view
~~~

# Scalability

Index scoped book context and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior book context unchanged.

# Serialization

Versioned scope, BookId, FundId and ProgrammeId, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Programme B sees no eligible balance for A.
