## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Noncash consideration leg; planned design only, no implementation claimed. -->

# Ownership

This file owns recording exact individual nonmonetary measures.

# Does not own

This file does not own finding a valuation or aggregating unrelated units.

# Invariants

Keep original unit and quantity; unavailable valuation is not zero.

# Integration

~~~text
Typed amount and unit reference
   ↓
Noncash consideration leg
   ↓
Consideration validator
~~~

# Scalability

Stream by leg.

# Determinism

Pin unit edition and exact quantity.

# Resource safety

Check exact arithmetic and don't default missing values.

# Errors

MissingQuantity, UnknownUnit and ValuationUnavailable differ.

# Serialization

Store exact noncash amount, unit and source.

# Testing

**Proposed; NotRun.** USD12 and two noncash units remain separate legs, not one total.
