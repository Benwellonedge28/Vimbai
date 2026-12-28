# dimensions/semantic/count_kind.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is a row in `dimensions/semantic/quantity_kind.rs`.

<!-- Dimensional neutrality is not count compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns semantic identity and admission of compatible count quantities.

# Does not own

This file does not own promoting a business observation or choosing unit-rate policy.

# Invariants

Count and ratio may share physical exponent vector, but do not combine by dimension alone. Count additions require same declared counted kind or approved qualified conversion. Measured zero count differs from no observation, and zero denominator is a typed invalid ratio operation.

# Integration

~~~text
Typed exact magnitudes and kind descriptors
   ↓
Dimensional neutrality is not count compatibility
   ↓
Common quantity and Costing consumers
~~~

# Scalability

Validate each element with explicit resource budgets.

# Determinism

Pin kind and registry edition; exact normalized tuples reproduce result.

# Resource safety

Avoid implicit coercion or silently clipping invalid counts.

# Errors

CountKindMismatch, QuantityAbsent, DivisionByZero.

# Serialization

Exact quantity/unit and kind, typed presence/result.

# Testing

**Proposed; NotRun.** Count and ratio rejected on addition despite both dimensionless. 1/3 plus 2/3 same count kind gives exact 1.
