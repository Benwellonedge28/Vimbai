<!-- Original dispatch outcome lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve admitted record after response loss without duplicate effects.

# Does not own

This file does not own rerunning dispatch or cross-Book disclosure.

# Invariants

Same scoped ID and digest may recover one admitted record; modified payload conflicts.

# Integration

~~~text
Original operation, semantic digest and owner receipt
   ↓
Original dispatch outcome lookup
   ↓
Restart coordinator
~~~

# Scalability

Use indexed receipt lookups by scoped ID.

# Determinism

Canonical binding must distinguish scope and revisions.

# Resource safety

Unknown result does not license new operation.

# Errors

OutcomeUnknown and IntentConflict.

# Serialization

Keep receipt and original attempt key reusable.

# Testing

**Proposed; NotRun.** Lose reply after write, then retry once without new allocation.
