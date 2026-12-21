<!-- Distinguish debt/credit limit from available cash; planned design only, no implementation claimed. -->

# Ownership

This file owns Credit-related view, not available balance.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Limit not present bank funds.

# Integration

~~~text
Qualified scoped category and provider observations
   ↓
Distinguish debt/credit limit from available cash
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

**Proposed; NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis.
