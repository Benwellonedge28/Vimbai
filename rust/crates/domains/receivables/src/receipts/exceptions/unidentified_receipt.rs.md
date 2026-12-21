<!-- Leave unknown payer unallocated; planned design only, no implementation claimed. -->

# Ownership

This file owns Unidentified evidence queue.

# Does not own

This file does not own Credentials, network operations, payment execution, and authoritative journal mutation.

# Invariants

No assignment based on similar debtor name or amount.

# Integration

~~~text
Observed amount and unavailable identity mapping
   ↓
Leave unknown payer unallocated
   ↓
Authorized administrative and historical evidence consumers
~~~

# Scalability

Page scoped facts and receipts under a fixed complete cut.

# Determinism

Pin original stable ID, exact native roles and effective revision.

# Resource safety

No mutation or disclosure from missing or stale proof.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact scoped original evidence with separate qualification status.

# Testing

**Proposed; NotRun.** Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation.
