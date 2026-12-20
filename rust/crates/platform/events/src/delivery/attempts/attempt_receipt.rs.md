<!-- Delivery attempt is transport evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns record accepted attempt status only.

# Does not own

This file does not own marking business effect applied.

# Invariants

Consumer inability to apply leaves attempted transport accepted, not completed.

# Integration

~~~text
Attempt identity and transport acknowledgment
   ↓
Delivery attempt is transport evidence
   ↓
Review status display
~~~

# Scalability

Page by original delivery key.

# Determinism

Pin attempt and authorization times.

# Resource safety

Do not expose restricted payload in trace.

# Errors

ConsumerOutcomeUnknown.

# Serialization

Preserve transport receipt and missing owner outcome separately.

# Testing

**Proposed; NotRun.** Transport success with consumer failure leaves no business completion.
