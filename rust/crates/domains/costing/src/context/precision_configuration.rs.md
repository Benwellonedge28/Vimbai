<!-- Exact arithmetic compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns declared precision and compatibility rules for adapter outputs.

# Does not own

This file does not own owner numerical formulas.

# Invariants

Numeric equivalence requires exact value, unit and undefined status; floats may be shown only as legacy evidence

# Integration

~~~text
Calculation owner result and adapter output
   ↓
Exact arithmetic compatibility
   ↓
Costing qualifications
~~~

# Scalability

bound exact operand sizes explicitly

# Determinism

pin numeric policy and representation version

# Resource safety

reject silent precision truncation

# Errors

PrecisionLoss, ResultMismatch

# Serialization

exact operands and typed undefined outcome

# Testing

**Proposed; NotRun.** Equivalent owner/adapter results pass exact equality; float-only legacy output never promotes.
