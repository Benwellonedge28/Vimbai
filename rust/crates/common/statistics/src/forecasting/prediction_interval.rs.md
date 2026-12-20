<!-- Forecast predictive interval status; planned design only, no implementation claimed. -->

# Ownership

This file owns preserving upper/lower bounds and independent availability under a model revision.

# Does not own

This file does not own using interval absence as certainty or certifying actual outcomes.

# Invariants

A point estimate is not an interval; missing bound or out-of-horizon data remains explicit and cannot be rendered as zero uncertainty.

# Integration

~~~text
Pinned compatible forecast estimator and bounds
   ↓
Forecast predictive interval status
   ↓
Authorized forecast view
~~~

# Scalability

Page intervals by scoped series/horizon.

# Determinism

Freeze method, confidence descriptor and origin.

# Resource safety

Reject invalid ordering without leaking input values.

# Errors

UnavailableInterval, InvalidBounds and HorizonMissing differ.

# Serialization

Store point ref, optional typed bounds and method revision.

# Testing

**Proposed; NotRun.** A t2 result with missing bounds still shows the supported point estimate without claiming zero forecast uncertainty.
