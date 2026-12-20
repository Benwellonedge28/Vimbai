<!-- Separate scheduled obligation from observed draw; planned design only, no implementation claimed. -->

# Ownership

This file owns Debt service forecast inputs.

# Does not own

This file does not own Loan commitments or settlements.

# Invariants

Unknown rates or balances remain missing, not zero.

# Integration

~~~text
Qualified debt schedule
   ↓
Separate scheduled obligation from observed draw
   ↓
Forecast
~~~

# Scalability

Page facilities.

# Determinism

Pin source terms.

# Resource safety

No automatic borrowing.

# Errors

ScheduleIncomplete.

# Serialization

Draw terms and due capacity.

# Testing

**Proposed; NotRun.** 1000 limit and 200 verified draw stay distinct.
