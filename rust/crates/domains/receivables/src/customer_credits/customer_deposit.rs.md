<!-- Classify customer deposit evidence independent of AR; planned design only, no implementation claimed. -->

# Ownership

This file owns Deposit observation and pending linkage.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Not invoice funds applied or custody by Vimbai.

# Integration

~~~text
External USD30 observation and qualified source proof
   ↓
Classify customer deposit evidence independent of AR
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

**Proposed; NotRun.** USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once.
