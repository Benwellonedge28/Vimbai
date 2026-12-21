<!-- Stable request intent key; planned design only, no implementation claimed. -->

# Ownership

This file owns identify original confirmed service request despite lost reply.

# Does not own

This file does not own reissuing downstream actions.

# Invariants

Same ID and digest returns original; changes conflict and unknown downstream not failed.

# Integration

~~~text
Scoped operation and prior confirmation
   ↓
Stable request intent key
   ↓
Request owner
~~~

# Scalability

Index by Book, requester and request key.

# Determinism

Pin canonical digest and current owner readback.

# Resource safety

Do not reissue absent original result.

# Errors

OutcomeUnknown, IntentConflict.

# Serialization

Store accepted request ID and downstream state separately.

# Testing

**Proposed; NotRun.** Lost reply recovers one request and no duplicate service.
