<!-- Tenant-scoped backlog pressure; planned design only, no implementation claimed. -->

# Ownership

This file owns observing backlog and deferral for one namespace.

# Does not own

This file does not own erasing accepted deliveries or setting semantic recipient limit.

# Invariants

One saturated tenant does not block another within available resources. Deferred does not imply failed delivery.

# Integration

~~~text
Scoped queue observations and policy
   ↓
Tenant-scoped backlog pressure
   ↓
Admission and monitoring
~~~

# Scalability

Track bounded namespace counters and durable continuation.

# Determinism

Use pinned policy and stable cursor.

# Resource safety

Preserve records and suppress payload data in counters.

# Errors

TenantDeferred differs from SystemUnavailable.

# Serialization

Store namespace, budget revision and durable cursor.

# Testing

**Proposed; NotRun.** Saturate A; B continues; all durable A records remain.
