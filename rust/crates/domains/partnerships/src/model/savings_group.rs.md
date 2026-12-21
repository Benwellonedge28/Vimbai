<!-- Distinguish pooled commitments from confirmed balance; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish pooled commitments from confirmed balance for GroupId, contribution schedule and verified receipts.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Pledged funds cannot qualify payout capacity

# Integration

~~~text
Scoped GroupId, contribution schedule and verified receipts
   ↓
Distinguish pooled commitments from confirmed balance
   ↓
Authorized savings group view
~~~

# Scalability

Index scoped savings group and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior savings group unchanged.

# Serialization

Versioned scope, GroupId, contribution schedule and verified receipts, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Three USD20 pledges and two receipts give USD40 confirmed.
