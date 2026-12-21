<!-- Requested leave not consumed; planned design only, no implementation claimed. -->

# Ownership

This file owns store exact draft duration with original scope.

# Does not own

This file does not own debiting balance or awarding cash.

# Invariants

0.75 requested of 2.50 doesn't reduce; approved consume only once leaves 1.75.

# Integration

~~~text
Qualified worker plan and original request
   ↓
Requested leave not consumed
   ↓
Leave approval inbox
~~~

# Scalability

Page scoped requests by event.

# Determinism

Pin exact day basis and period.

# Resource safety

Missing quantity not zero.

# Errors

RequestedQuantityMissing.

# Serialization

Keep actual held balance and request separately.

# Testing

**Proposed; NotRun.** Draft leaves 2.50 unchanged.
