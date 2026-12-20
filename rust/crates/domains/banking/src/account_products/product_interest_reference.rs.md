<!-- Record rate description without implying earned cash; planned design only, no implementation claimed. -->

# Ownership

This file owns Interest reference, not settlement or accrual.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

No posting from price/reference data.

# Integration

~~~text
Versioned original provider terms and advertised basis
   ↓
Record rate description without implying earned cash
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted.
