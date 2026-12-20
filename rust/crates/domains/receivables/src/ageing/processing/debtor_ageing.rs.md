<!-- Avoid aggregating same display debtor; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped buckets with exact sums.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Swapped debtor assignments with equal amount fail.

# Integration

~~~text
Stable debtor and verified item receipts
   ↓
Avoid aggregating same display debtor
   ↓
Authorized administrative and owner evidence consumers
~~~

# Scalability

Page fixed authorized observations and independently verified owner receipts.

# Determinism

Pin original identity and native Money/date roles.

# Resource safety

Preserve historical evidence and withhold partial claims.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry original scoped references and explicit proof class.

# Testing

**Proposed; NotRun.** Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation.
