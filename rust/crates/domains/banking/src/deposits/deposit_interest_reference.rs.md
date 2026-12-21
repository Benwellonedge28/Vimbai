<!-- Separate indicative rate from observed payment; planned design only, no implementation claimed. -->

# Ownership

This file owns Two roles independently tracked.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Rate metadata not settlement or journal.

# Integration

~~~text
Qualified contract rate evidence and independent observed interest
   ↓
Separate indicative rate from observed payment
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
