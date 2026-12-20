<!-- Separate receipt and financial lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns separate receipt and financial lineage for DonationReceipt and durable LedgerReceiptRef.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Receipt evidence cannot establish recognized or posted status

# Integration

~~~text
Scoped DonationReceipt and durable LedgerReceiptRef
   ↓
Separate receipt and financial lineage
   ↓
Authorized provenance view
~~~

# Scalability

Index scoped provenance and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior provenance unchanged.

# Serialization

Versioned scope, DonationReceipt and durable LedgerReceiptRef, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** USD30 receipt with recognition pending produces no ledger claim.
