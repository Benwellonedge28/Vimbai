<!-- Budget reserve vs actual utilization; planned design only, no implementation claimed. -->

# Ownership

This file owns read owner-qualified reserved/available/actual figures separately.

# Does not own

This file does not own creating spending outcome.

# Invariants

USD100 baseline, confirmed reserved30 and qualified available70 not proof of actual spending.

# Integration

~~~text
Budget owner refs and optional Accounting proof
   ↓
Budget reserve vs actual utilization
   ↓
Metric inputs
~~~

# Scalability

Aggregate only one exact scope/currency/cut.

# Determinism

Pin receipts and effective basis.

# Resource safety

Do not label reserve ratio as spend ratio.

# Errors

ActualsUnverified.

# Serialization

Keep base, reserve, available and actual measure roles.

# Testing

**Proposed; NotRun.** Withhold accounting proof; actual spend remains unverified.
