<!-- Availability evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns project covered qualified capacity by occurrence.

# Does not own

This file does not own reserving resources or dispatching.

# Invariants

Qualified 10 must remain independent of requested 12 and any uncovered provider data.

# Integration

~~~text
Carrier capacity receipt and covered time frame
   ↓
Availability evidence
   ↓
Capacity planning
~~~

# Scalability

Page by carrier scope and interval.

# Determinism

Pin precise unit/edition and occurrence.

# Resource safety

Missing coverage not zero or availability.

# Errors

CoverageUnknown, UnitMismatch.

# Serialization

Keep exact capacity and owner witness.

# Testing

**Proposed; NotRun.** Scope-mismatched 10 cannot qualify route availability.
