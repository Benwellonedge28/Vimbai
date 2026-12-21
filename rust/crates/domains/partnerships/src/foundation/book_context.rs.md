<!-- Keep Book access independent of ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns keep book access independent of ownership for BookId, PartnerRef and current Book grant.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Interest by itself conveys no Book permissions

# Integration

~~~text
Scoped BookId, PartnerRef and current Book grant
   ↓
Keep Book access independent of ownership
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

Versioned scope, BookId, PartnerRef and current Book grant, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Authorized viewer sees 30 percent while partner cannot access.
