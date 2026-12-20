<!-- Keep separate position roles under one cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact case-qualified snapshot fields.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Observed100 minus restricted20 not automatically spendable80.

# Integration

~~~text
Observed, restricted and availability evidence
   ↓
Keep separate position roles under one cut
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
