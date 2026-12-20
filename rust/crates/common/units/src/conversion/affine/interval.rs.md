<!-- Affine intervals scale without point offsets; planned design only, no implementation claimed. -->

# Ownership

This file owns typed conversion of difference or span between qualified units.

# Does not own

This file does not own validating source measurement or deciding a scientific cutoff.

# Invariants

For qualified affine interval use admitted rational scale only; absolute points use scale plus offset. Distinguish both quantities by semantic kind before comparison or addition. Conflicting rules at same edition leave unqualified result instead of arbitrary selection.

# Integration

~~~text
Typed interval and authoritative conversion rule
   ↓
Affine intervals scale without point offsets
   ↓
Measurement and reporting adapters
~~~

# Scalability

Bound precision and work separately from permissible legitimate data magnitudes.

# Determinism

Pin exact factor, direction, interval kind and rule edition.

# Resource safety

Reject absolute/interval confusion before arithmetic.

# Errors

QuantityKindMismatch, FactorConflict, BasisUnavailable.

# Serialization

Unit IDs, affine basis and exact factor, interval kind and result.

# Testing

**Proposed; NotRun.** A span of 10 degrees C maps to 18 degrees F; a point at 10 maps to 50 under same rule.
