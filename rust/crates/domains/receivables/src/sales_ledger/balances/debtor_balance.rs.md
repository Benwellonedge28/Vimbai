<!-- Aggregate only same stable debtor; planned design only, no implementation claimed. -->

# Ownership

This file owns Per-debtor balance or unresolved.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Wrong holder mapping blocks even equal balances.

# Integration

~~~text
Scoped exact open items and receipts
   ↓
Aggregate only same stable debtor
   ↓
Authorized administrative and historical consumers
~~~

# Scalability

Page protected records under stable owner scope and cursor.

# Determinism

Pin original stable ids, native quantity or currency and policy/version cuts.

# Resource safety

No action or scope expansion inferred from changed or incomplete evidence.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry exact underlying reference and clearly separate proof stages.

# Testing

**Proposed; NotRun.** Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation.
