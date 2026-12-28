# conversion/affine/absolute_value.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A reading on a scale, as a thermometer gives it. A difference is in `conversion/engine.rs`, and which of the two is meant has to be said.

| Rule | Where it is tested |
| --- | --- |
| 0 °C is 273.15 K, and a rise of 1 °C is a rise of 1 K | `a_reading_moves_with_the_zero_and_a_difference_does_not` |

<!-- Absolute affine conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns applying allowed scale and offset to qualified absolute readings.

# Does not own

This file does not own converting differences or selecting among competing factors.

# Invariants

Absolute values may apply the pinned offset. Intervals use a separate contract and must not inherit offset.

# Integration

~~~text
Qualified absolute reading and factor edition
   ↓
Absolute affine conversion
   ↓
Converted quantity reader
~~~

# Scalability

Evaluate independent values under exact arithmetic budget.

# Determinism

Pin exact rational factor and offset.

# Resource safety

Fail on conflicting factor or invalid scale before calculation.

# Errors

UnknownFactor, KindMismatch and ConflictingFactors differ.

# Serialization

Store underlying original value, target unit, factor and offset refs.

# Testing

**Proposed; NotRun.** 10°C absolute gives 50°F using 9/5 and 32; an interval input is routed separately.
