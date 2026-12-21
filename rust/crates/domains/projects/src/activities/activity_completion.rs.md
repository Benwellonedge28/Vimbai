<!-- Accepted activity completion; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify authoritative activity complete result.

# Does not own

This file does not own inferring work from reported percentage.

# Invariants

Submitted 100% with pending checklist stays submitted, not accepted.

# Integration

~~~text
Submitted revision and accepted checklist result
   ↓
Accepted activity completion
   ↓
Activity progress
~~~

# Scalability

Read by original activity and attempt.

# Determinism

Match exact revision and required scope.

# Resource safety

No same-value equivalence field fallback.

# Errors

CompletionUnverified.

# Serialization

Serialize reported and accepted states independently.

# Testing

**Proposed; NotRun.** 100% may be reported but acceptance stays pending.
