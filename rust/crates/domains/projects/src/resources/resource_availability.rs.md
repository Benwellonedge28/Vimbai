<!-- Verified capacity not blank calendar; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify available quantity under authoritative resource cut.

# Does not own

This file does not own allocating requested capacity.

# Invariants

Eight qualified hours do not admit concurrent six-plus-six; unknown available is not free time.

# Integration

~~~text
Resource calendar and authority evidence
   ↓
Verified capacity not blank calendar
   ↓
Reservation planner
~~~

# Scalability

Partition exact time windows.

# Determinism

Pin calendar edition and exact hours.

# Resource safety

No fallback from missing owner coverage.

# Errors

AvailabilityUnknown, CapacityExceeded.

# Serialization

Carry interval and qualified amount refs.

# Testing

**Proposed; NotRun.** Omit coverage then show unknown, not eight unallocated.
