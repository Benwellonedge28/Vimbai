<!-- Maintain exact native currency positions; planned design only, no implementation claimed. -->

# Ownership

This file owns Native balance per distinct currency.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Unknown FX cannot silently default to identity.

# Integration

~~~text
Qualified movements and CurrencyId
   ↓
Maintain exact native currency positions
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

**Proposed; NotRun.** A contract's amended rate is not retroactive unless explicitly authorized; old events retain their original basis. Missing verified FX cannot be replaced by rate 1.
