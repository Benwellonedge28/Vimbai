<!-- Bind register to Book without adding grants; planned design only, no implementation claimed. -->

# Ownership

This file owns bind register to book without adding grants for PartnershipId, BookId and binding rev.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Book association is not permission for every partner

# Integration

~~~text
Scoped PartnershipId, BookId and binding rev
   ↓
Bind register to Book without adding grants
   ↓
Authorized book binding view
~~~

# Scalability

Index scoped book binding and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior book binding unchanged.

# Serialization

Versioned scope, PartnershipId, BookId and binding rev, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Unprivileged 30 percent partner cannot read Book.
