<!-- Read exact restricted balance by programme; planned design only, no implementation claimed. -->

# Ownership

This file owns read exact restricted balance by programme for RestrictionCut and exact denominated amounts.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Fund totals not all eligible for any purpose

# Integration

~~~text
Scoped RestrictionCut and exact denominated amounts
   ↓
Read exact restricted balance by programme
   ↓
Authorized restricted balance view
~~~

# Scalability

Index scoped restricted balance and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior restricted balance unchanged.

# Serialization

Versioned scope, RestrictionCut and exact denominated amounts, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Only programme A can see its USD30 eligible balance.
