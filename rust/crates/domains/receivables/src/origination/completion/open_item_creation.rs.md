<!-- Verify one accepted original open item; planned design only, no implementation claimed. -->

# Ownership

This file owns Same original item on replay.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

No payable from equivalent quote in another scope.

# Integration

~~~text
Issued scope and exact owner creation receipt
   ↓
Verify one accepted original open item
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

**Proposed; NotRun.** An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it.
