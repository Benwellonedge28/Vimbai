<!-- Keep separately scoped entity evidence trees; planned design only, no implementation claimed. -->

# Ownership

This file owns Two scoped reconciliations or mismatch.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

Same amount cannot net or merge distinct debtors.

# Integration

~~~text
Exact original IDs, tenant, entity and owner cut
   ↓
Keep separately scoped entity evidence trees
   ↓
Authorized administrative or historical monitoring views
~~~

# Scalability

Page scoped native evidence under one immutable covered cut.

# Determinism

Pin original references, native amounts and effective/read versions.

# Resource safety

Retain explicit gaps; no action or disclosure from unqualified state.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry separate observation and durable outcome evidence with exact owner references.

# Testing

**Proposed; NotRun.** Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation.
