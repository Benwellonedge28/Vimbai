<!-- Projected income separated from verified cash; planned design only, no implementation claimed. -->

# Ownership

This file owns linking expected amounts and timing assumptions to a Finance forecast.

# Does not own

This file does not own certifying available cash or posting owner transactions.

# Invariants

Expected receipts do not increase verified liquidity. Consider cutoffs, exact units and observed qualifications independently.

# Integration

~~~text
Forecast inputs and independently qualified balances
   ↓
Projected income separated from verified cash
   ↓
Finance forecast
~~~

# Scalability

Page scopes and periods.

# Determinism

Pin assumptions and observation editions.

# Resource safety

Read only; neither forecast nor capacity moves funds.

# Errors

MissingAssumption and UnverifiedActual differ.

# Serialization

Keep forecast amount, currency, cutoff and source category separate from actuals.

# Testing

**Proposed; NotRun.** USD100 verified less USD40 committed leaves USD60 despite USD50 forecast income.
