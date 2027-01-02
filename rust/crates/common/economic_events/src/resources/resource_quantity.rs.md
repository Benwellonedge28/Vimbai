## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`ResourceLeg`: a resource and an exact quantity in a unit of the Units crate, never below nothing.

<!-- Exact event resource quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns recording exact typed measure, units and qualifier independently from price.

# Does not own

This file does not own valuation aggregation or financial recognition.

# Invariants

Missing, invalid and observed zero are distinct. Compatibility balance output remains separate from qualified quantities.

# Integration

~~~text
Measured record and qualified Units identity
   ↓
Exact event resource quantity
   ↓
Economic observation validator
~~~

# Scalability

Stream individual measurements under exact-number budget.

# Determinism

Freeze unit, measure basis and source edition.

# Resource safety

Do not rewrite a legacy source or substitute a compatible display value.

# Errors

MissingQuantity, InvalidQuantity and IncompatibleBasis differ.

# Serialization

Store exact magnitude, typed presence, unit and provenance.

# Testing

**Proposed; NotRun.** A qualified exact zero remains zero; malformed quantity and null are not converted to zero.
