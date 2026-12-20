<!-- Financial request original outcome recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve scoped charge operation and retain owner status.

# Does not own

This file does not own reposting or executing disbursement.

# Invariants

Lost local reply recovers original ID; downstream missing receipt remains OutcomeUnknown, not posted.

# Integration

~~~text
Original operation, allocation state and owner lookup
   ↓
Financial request original outcome recovery
   ↓
Recovery review
~~~

# Scalability

Index original scoped attempts.

# Determinism

Same canonical intent and exact charge proof required.

# Resource safety

Do not duplicate downstream requests.

# Errors

OutcomeUnknown, IntentConflict.

# Serialization

Keep local effect and qualified financial proof separately.

# Testing

**Proposed; NotRun.** Interrupt after local commit; resume once and no posted assertion.
