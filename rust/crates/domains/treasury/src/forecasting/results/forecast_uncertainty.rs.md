<!-- Preserve uncertainty separately from amount; planned design only, no implementation claimed. -->

# Ownership

This file owns Scenario confidence evidence.

# Does not own

This file does not own Confirming future cash.

# Invariants

Unknown precision does not become certainty or current cash.

# Integration

~~~text
Forecast assumptions
   ↓
Preserve uncertainty separately from amount
   ↓
Planning
~~~

# Scalability

Bound scenarios.

# Determinism

Freeze confidence basis.

# Resource safety

No funds commitments.

# Errors

ConfidenceUnavailable.

# Serialization

Scenario and evidence status.

# Testing

**Proposed; NotRun.** USD20 expected retains forecast qualifier.
