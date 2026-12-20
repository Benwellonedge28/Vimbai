<!-- Separate scheduled collections from receipt facts; planned design only, no implementation claimed. -->

# Ownership

This file owns Forecast receivable inputs.

# Does not own

This file does not own Applying receipts.

# Invariants

A due amount remains forecast, never current cash from aging.

# Integration

~~~text
AR dates
   ↓
Separate scheduled collections from receipt facts
   ↓
Forecast
~~~

# Scalability

Page due amounts.

# Determinism

Pin receivable scope.

# Resource safety

No automation of collection.

# Errors

CashUnverified.

# Serialization

Due date amount and state.

# Testing

**Proposed; NotRun.** Expected USD20 not current cash.
