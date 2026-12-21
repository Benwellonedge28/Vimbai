<!-- Retain governance before and after date cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns retain governance before and after date cuts for ApprovalRef, EffectiveDate and BoardEdition.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Old decisions stay visible but not reusable after authority changes

# Integration

~~~text
Scoped ApprovalRef, EffectiveDate and BoardEdition
   ↓
Retain governance before and after date cuts
   ↓
Authorized effective date view
~~~

# Scalability

Index scoped effective date and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior effective date unchanged.

# Serialization

Versioned scope, ApprovalRef, EffectiveDate and BoardEdition, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** New edition removal blocks attempt against new action.
