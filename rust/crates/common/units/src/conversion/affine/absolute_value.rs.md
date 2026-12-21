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
