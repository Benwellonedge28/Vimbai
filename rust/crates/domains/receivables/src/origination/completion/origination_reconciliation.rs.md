<!-- Compare origination IDs independently of values; planned design only, no implementation claimed. -->

# Ownership

This file owns Matched original evidence or conflict.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Same amounts with swapped debtor identities fail.

# Integration

~~~text
Issued original and stable debtor/item refs
   ↓
Compare origination IDs independently of values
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
