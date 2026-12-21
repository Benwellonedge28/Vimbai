# Ownership

This file owns composition of scoped cash observations and separately qualified availability.

# Does not own

This file does not own bank proof, spending authority, payments or Treasury execution.

# Invariants

Do not derive spendability from a placeholder or balance-minus-restrictions arithmetic alone.

# Integration

~~~text
qualified balance and restrictions
   ↓
cash view
   ↓
scoped Treasury readback
~~~

# Scalability

Use bounded resumable reads per account and currency.

# Determinism

Pin balance, restrictions and available-basis editions at a fixed cut.

# Resource safety

The projection invokes no provider operation and cannot change account balances.

# Errors

AvailabilityUnqualified is not a numeric zero.

# Serialization

Represent placeholder, observed, restricted and available as separate tagged values with provenance references.

# Testing

Proposed; NotRun. Given a zero placeholder, USD 100 observed and USD 20 restricted without availability evidence, show the distinct facts; do not return USD 80 available.

Provenance: pinned owner source, line 2007; original design case `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#C`.
