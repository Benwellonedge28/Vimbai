<!-- Known-as-of forecast input request; planned design only, no implementation claimed. -->

# Ownership

This file owns binding scope, observation cutoff and intended forecast horizon.

# Does not own

This file does not own choosing authority, training on available future actuals or claiming outcomes.

# Invariants

The request freezes forecast origin and permitted data cutoffs before model selection. Later actuals may evaluate performance but not update historical input.

# Integration

~~~text
Forecast request and scope evidence
   ↓
Known-as-of forecast input request
   ↓
Forecast planner
~~~

# Scalability

Read eligible inputs in scoped pages.

# Determinism

Pin declared origin, recorded cutoff and features.

# Resource safety

Reject held-out information in the training binding.

# Errors

UnknownOrigin, FutureObservation and UnavailableFeature differ.

# Serialization

Store scope, origin and known-as-of criteria.

# Testing

**Proposed; NotRun.** Origin t2 cannot include actual value 99 received t3.
