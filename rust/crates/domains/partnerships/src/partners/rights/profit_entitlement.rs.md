<!-- Explain residual cent recipient; planned design only, no implementation claimed. -->

# Ownership

This file owns explain residual cent recipient for ProfitBasis, qualified ratio and stable allocation IDs.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

No fallback ordering by supplied list position

# Integration

~~~text
Scoped ProfitBasis, qualified ratio and stable allocation IDs
   ↓
Explain residual cent recipient
   ↓
Authorized profit entitlement view
~~~

# Scalability

Index scoped profit entitlement and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior profit entitlement unchanged.

# Serialization

Versioned scope, ProfitBasis, qualified ratio and stable allocation IDs, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Input reorder still awards same participant residual cent.
