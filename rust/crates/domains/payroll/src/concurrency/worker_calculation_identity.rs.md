<!-- Worker result exact calculation key; planned design only, no implementation claimed. -->

# Ownership

This file owns bind eligible original computation to stable assignment and period.

# Does not own

This file does not own determining salary or initiating payout.

# Invariants

A1 and A2 remain distinct computation scopes even if same amount/hour total.

# Integration

~~~text
Scoped worker, assignment, period and approved time evidence
   ↓
Worker result exact calculation key
   ↓
Calculation trace and reconciliation
~~~

# Scalability

Index stable multi-part keys.

# Determinism

Pin run edition and original approved effective cut.

# Resource safety

No alias dedup by printed names/amounts.

# Errors

CalculationIdentityMismatch.

# Serialization

Serialize only qualified inputs and exact source identity refs.

# Testing

**Proposed; NotRun.** Swap assignment at same hours; prevent reuse.
