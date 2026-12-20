<!-- Pinned stock measurements; planned design only, no implementation claimed. -->

# Ownership

This file owns binding to approved unit conversion revision.

# Does not own

This file does not own Common arithmetic.

# Invariants

Unit factor is immutable per original stock line.

# Integration

~~~text
Approved unit registry
   ↓
Pinned stock measurements
   ↓
Inventory line validation
~~~

# Scalability

Batch lookup by unique revision key.

# Determinism

Use exact conversion with a frozen version.

# Resource safety

No factor guessing for variable packs.

# Errors

MeasurementUnresolved, UnitMismatch.

# Serialization

Store count unit, basis unit and conversion reference.

# Testing

**Proposed; NotRun.** R1 twelve units per carton preserves 36 despite replacement R2 of ten.
