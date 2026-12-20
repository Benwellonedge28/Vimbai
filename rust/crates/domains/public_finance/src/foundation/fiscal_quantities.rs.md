<!-- Observed fiscal quantity coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns exact qualified count independently of planned target.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Aggregate verified observed deliveries only and carry coverage gap and scope separately.

# Integration

~~~text
Programme evidence owner
   ↓
Observed fiscal quantity coverage
   ↓
Oversight aggregate
~~~

# Scalability

Bound work by scoped records and stable continuation; no implicit total cap.

# Determinism

Pin Book, effective cut, configuration and owner evidence before evaluating.

# Resource safety

Use exact arithmetic, honor cancellation and preserve previous durable state.

# Errors

WrongScope, UnverifiedEvidence, Incomplete when corresponding qualification fails.

# Serialization

planned_qty, observed_qty, coverage enum

# Testing

**Proposed; NotRun.** Planned100 and verified73 show observed73 and gap; no beneficiary details or achieved flag.
