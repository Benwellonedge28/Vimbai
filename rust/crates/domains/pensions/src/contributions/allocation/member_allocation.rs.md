<!-- Apply receipt observation to qualified member; planned design only, no implementation claimed. -->

# Ownership

This file owns apply receipt observation to qualified member for ReceiptRef, MemberId and allocation evidence.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Require current matching scheme and member before projected applied balance

# Integration

~~~text
Scoped ReceiptRef, MemberId and allocation evidence
   ↓
Apply receipt observation to qualified member
   ↓
Authorized member allocation view
~~~

# Scalability

Read scoped member allocation by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding member allocation state.

# Serialization

Versioned scope, ReceiptRef, MemberId and allocation evidence, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD80 allocated once and USD20 remains outstanding.
