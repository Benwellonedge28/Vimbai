<!-- Verify actual owner's debtor balance independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified balance reference or mismatch.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Projection is not authority.

# Integration

~~~text
Scoped original receipts and owner snapshot
   ↓
Verify actual owner's debtor balance independently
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
