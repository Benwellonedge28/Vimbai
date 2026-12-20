<!-- Provider health classification; planned design only, no implementation claimed. -->

# Ownership

This file owns mapping owner health observations to evidence suitable for readiness evaluation.

# Does not own

This file does not own determining legacy UI layout or granting actions.

# Invariants

An unexpected provider response can be shown as unknown internally without rewriting the old display behavior; it never proves ready.

# Integration

~~~text
Provider health port
   ↓
Provider health classification
   ↓
Readiness evaluation
~~~

# Scalability

Process one scoped observation at a time.

# Determinism

Pin status-mapping revision and retain observation times.

# Resource safety

Do not forward provider-specific sensitive fields to consumers.

# Errors

HealthUnknown, HealthExpired and ProvenUnavailable differ.

# Serialization

Keep owner, observed revision, status and time, separate from layout hints.

# Testing

**Proposed; NotRun.** An unknown response does not admit a protected effect even if the compatibility view uses full layout.
