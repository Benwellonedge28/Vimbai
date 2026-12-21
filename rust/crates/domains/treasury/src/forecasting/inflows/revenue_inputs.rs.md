<!-- Separate predicted cash from accrual revenue; planned design only, no implementation claimed. -->

# Ownership

This file owns Modeled revenue cash timings.

# Does not own

This file does not own Recognizing revenue.

# Invariants

A revenue plan is not invoice settlement or bank funds.

# Integration

~~~text
Approved scenario
   ↓
Separate predicted cash from accrual revenue
   ↓
Forecast
~~~

# Scalability

Page modeled cash dates.

# Determinism

Pin conversion assumptions.

# Resource safety

No current balance mutation.

# Errors

TimingAssumptionMissing.

# Serialization

Accounting amount and modeled cash timing.

# Testing

**Proposed; NotRun.** USD20 future modeled separately.
