<!-- Unused credit is not cash; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting limit, verified draws and available notional under approved terms.

# Does not own

This file does not own funding disbursement or granting borrowing permission.

# Invariants

Only qualified draw evidence reduces unused notional and unused notional is not spendable cash.

# Integration

~~~text
Facility terms and draw receipts
   ↓
Unused credit is not cash
   ↓
Liquidity review
~~~

# Scalability

Page draws by scoped facility and currency.

# Determinism

Pin terms edition, as-of cutoff and consistent exact units.

# Resource safety

No booking or provider calls during projection.

# Errors

UnknownDrawCoverage and InconsistentCurrency block qualified notional.

# Serialization

Store limit, drawn, undrawn and current-cash fields separately.

# Testing

**Proposed; NotRun.** On USD1,000 facility with verified USD200 draw, USD800 unused is capacity only.
