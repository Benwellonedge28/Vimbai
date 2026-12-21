<!-- Expected option benefit; planned design only, no implementation claimed. -->

# Ownership

This file owns forecast comparison with explicit conditionality.

# Does not own

This file does not own authorizing spend or funding.

# Invariants

Better expected payback with missing approval remains a conditional candidate only.

# Integration

~~~text
Forecast and approval requirement
   ↓
Expected option benefit
   ↓
Business-case review
~~~

# Scalability

Page alternative projections.

# Determinism

Bind source model edition and scenario.

# Resource safety

Separate forecast inputs from measured fields.

# Errors

ApprovalMissing and Incomparable.

# Serialization

Carry assumptions, forecast horizon and no enactment receipt.

# Testing

**Proposed; NotRun.** Missing approval preserves forecast but never qualifies spend.
