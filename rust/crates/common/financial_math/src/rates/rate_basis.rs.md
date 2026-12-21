<!-- Exact rate basis; planned design only, no implementation claimed. -->

# Ownership

This file owns exact fraction, percent and basis-point interpretation.

# Does not own

This file does not own time-basis inference or rate lookup.

# Invariants

Basis labels are required; 100 bps is exactly 1/100. Explicit zero is valid, absent is missing. Conversion within a unit does not change the time convention.

# Integration

~~~text
Typed rate entry
   ↓
Exact rate basis
   ↓
Rate normalization
~~~

# Scalability

Stream independent operands without a fixed record cap.

# Determinism

Compare canonical quantities only after basis validation.

# Resource safety

Use checked exact arithmetic; do not use binary float as a lossless intermediary.

# Errors

MissingBasis, MissingRate and PrecisionUnsupported are distinct.

# Serialization

Carry schema edition, exact coefficient/scale, basis and explicit time convention.

# Testing

**Proposed; NotRun.** Assert 100 bps equals fraction 1/100, zero stays zero and absent is rejected.
