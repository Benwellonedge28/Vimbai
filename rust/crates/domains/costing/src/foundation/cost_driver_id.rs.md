<!-- Driver identity and attribution capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns typed identity for an eligible measured driver.

# Does not own

This file does not own reusing an already consumed cost portion.

# Invariants

Pin owner, method and driver revision; evidence reservation prevents attribution twice across methods.

# Integration

~~~text
Measured driver owner
   ↓
Driver identity and attribution capacity
   ↓
Allocation engine and attribution register
~~~

# Scalability

Resolve driver IDs by scope and stream eligible portions.

# Determinism

Pin weights and recipient order.

# Resource safety

Reject reused capacities transactionally.

# Errors

AttributionConflict, DriverMissing.

# Serialization

Encode driver ID, measure revision and attribution capacity reference.

# Testing

**Proposed; NotRun.** USD120 at weights3/1 gives90/30; competing method cannot reuse the same source portion.
