<!-- Historical pack conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve exact historical each quantity.

# Does not own

This file does not own authoring unit policy.

# Invariants

Three R1 cartons at 12 per carton remain 36 after R2 changes to 10; unknown variable package requires lot evidence.

# Integration

~~~text
Pinned unit edition and measured lot
   ↓
Historical pack conversion
   ↓
Migration verifier
~~~

# Scalability

Stream by scoped source partitions.

# Determinism

Use historical ratio and exact quantity.

# Resource safety

Do not round indivisible items or discard source measure.

# Errors

MissingMeasurement and IncompatibleUnit differ.

# Serialization

Store both units, ratio revision and exact result.

# Testing

**Proposed; NotRun.** Verify 36 remains unchanged after R2; absent variable lot proof stays unresolved.
