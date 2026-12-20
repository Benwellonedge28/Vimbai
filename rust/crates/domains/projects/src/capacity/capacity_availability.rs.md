<!-- Demand against witnessed hours; planned design only, no implementation claimed. -->

# Ownership

This file owns current scoped capacity observation evidence.

# Does not own

This file does not own creating allocations or staffing rights.

# Invariants

Eight verified hours cannot witness two admitted reservations of six against the same scope.

# Integration

~~~text
Availability evidence and covered time slice
   ↓
Demand against witnessed hours
   ↓
Resource reservation owner
~~~

# Scalability

Partition by scoped resource/time window.

# Determinism

Keep exact hours, interval and owner revision.

# Resource safety

Unknown availability does not become free capacity.

# Errors

CoverageUnknown and CapacityConflict.

# Serialization

Store covered period and receipt, never assign from estimate.

# Testing

**Proposed; NotRun.** Race six plus six against eight; never qualify both.
