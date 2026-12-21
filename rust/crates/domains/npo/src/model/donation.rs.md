<!-- Distinguish pledge and donation receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish pledge and donation receipt for PledgeId, exact face amount and verified receipt reference.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Pledge becoming due never confirms cash or issues receipt

# Integration

~~~text
Scoped PledgeId, exact face amount and verified receipt reference
   ↓
Distinguish pledge and donation receipt
   ↓
Authorized donation view
~~~

# Scalability

Index scoped donation and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior donation unchanged.

# Serialization

Versioned scope, PledgeId, exact face amount and verified receipt reference, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** USD30 confirmed for USD100 pledge leaves USD70 open.
