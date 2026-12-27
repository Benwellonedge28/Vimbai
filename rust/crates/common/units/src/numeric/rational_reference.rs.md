# numeric/rational_reference.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Figures are the exact fractions of `rust/crates/common/src/numeric`.

<!-- Exact rational unit quantity reference; planned design only, no implementation claimed. -->

# Ownership

This file owns binding exact numerator/denominator and qualified unit kind.

# Does not own

This file does not own defaulting missing quantities or setting rounding policies.

# Invariants

Invalid zero denominator differs from valid observed zero. Compatible exact rationals do not truncate through decimal display.

# Integration

~~~text
Typed exact numeric value and unit ref
   ↓
Exact rational unit quantity reference
   ↓
Quantity operations
~~~

# Scalability

Stream values with configured arithmetic budgets.

# Determinism

Normalize rational sign and scale deterministically.

# Resource safety

Check denominator and operand resources.

# Errors

InvalidDenominator, MissingQuantity and UnknownKind differ.

# Serialization

Store exact normalized ratio plus kind ref.

# Testing

**Proposed; NotRun.** 1/3 plus 2/3 of same kind is 1; absent and observed zero remain distinct.
