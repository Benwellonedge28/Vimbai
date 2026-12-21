<!-- Track unapplied receipts separately; planned design only, no implementation claimed. -->

# Ownership

This file owns track unapplied receipts separately for ReceiptId, amount and qualified allocation edges.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Do not infer recipient when receipt reference ambiguous

# Integration

~~~text
Scoped ReceiptId, amount and qualified allocation edges
   ↓
Track unapplied receipts separately
   ↓
Authorized unallocated view
~~~

# Scalability

Read scoped unallocated by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding unallocated state.

# Serialization

Versioned scope, ReceiptId, amount and qualified allocation edges, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** No allocation leaves full observed amount clearly unallocated.
