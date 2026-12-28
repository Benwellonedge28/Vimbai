<!-- In-flight cancellation uncertainty; planned design only, no implementation claimed. -->

# Ownership

This file owns track outstanding owner outcome without assumed failure.

# Does not own

This file does not own rerunning action or committing reversal.

# Invariants

Unknown receipt while canceling remains unknown until original readback.

# Integration

~~~text
Original pending operation and cancellation intent
   ↓
In-flight cancellation uncertainty
   ↓
Review monitor
~~~

# Scalability

Bound outstanding receipt polls per policy.

# Determinism

Keep semantic ID constant across retries.

# Resource safety

No fresh action under uncertainty.

# Errors

OutcomeUnknown, CancelIntentConflict.

# Serialization

Store operation ref and separate cancellation state.

# Testing

**Proposed; NotRun.** Suppress duplicate attempt after lost response while cancel pending.
