<!-- Keep contemplated and active effective dates separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep contemplated and active effective dates separate for ProposalEffectiveDate, recorded cut and consent receipt.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Date arrives without authority change when approval pending

# Integration

~~~text
Scoped ProposalEffectiveDate, recorded cut and consent receipt
   ↓
Keep contemplated and active effective dates separate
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

Versioned scope, ProposalEffectiveDate, recorded cut and consent receipt, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** July proposal leaves June and July ownership unchanged.
