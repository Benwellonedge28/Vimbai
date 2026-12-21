<!-- Track exact preregistered entitlement shares; planned design only, no implementation claimed. -->

# Ownership

This file owns track exact preregistered entitlement shares for EntitlementId, approved ratios and residual rule.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Tie break is stable by canonical ID, not display ordering

# Integration

~~~text
Scoped EntitlementId, approved ratios and residual rule
   ↓
Track exact preregistered entitlement shares
   ↓
Authorized entitlement view
~~~

# Scalability

Index scoped entitlement and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior entitlement unchanged.

# Serialization

Versioned scope, EntitlementId, approved ratios and residual rule, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** USD100.01 split resolves same penny regardless sort order.
