<!-- Read exact independently applied credit evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Applied and unused amounts distinctly.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

USD30 observed leaves USD100 until owner applies; no fund action.

# Integration

~~~text
Open item, qualified credit source and durable owner proof
   ↓
Read exact independently applied credit evidence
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
